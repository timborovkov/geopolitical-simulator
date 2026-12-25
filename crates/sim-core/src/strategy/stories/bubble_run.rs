//! Share and house prices that can run away from what stands behind them.
//!
//! Each month a price bubble grows or shrinks by a few visible causes: cheap credit,
//! fast growth, how banks are supervised, the economic system, a levy. A government that
//! acts can keep it small. One that does not gets a warning, and only a bubble left to
//! grow beyond that can burst; chance picks the month, never a date. All numbers are
//! authored game values, on a scale from 0 to 1000 that is shown as 0 to 100.
use super::super::views::{bps, gdp, money_text, name};
use super::effects::StoryTag;
use super::*;

/// From here on the central bank warns.
pub const BUBBLE_WARNING: i32 = 450;
/// From here on it can burst.
pub const BUBBLE_DANGER: i32 = 600;
/// A card about prices written for later is dropped when they have calmed down.
const BUBBLE_CALM: i32 = 300;
/// Years for which lenders and buyers remember a crash.
const BUBBLE_MEMORY_DAYS: u32 = 5 * 365;
const SUPERVISION_REST_DAYS: u32 = 180;
const SUPERVISION_SOURCE: &str = "Bank supervision";
const LEVY_SOURCE: &str = "Levy on share and property deals";
/// What the levy brings a year, in ten-thousandths of GDP.
const LEVY_YIELD: i32 = 2;
/// Months of industry kept to measure a year's growth.
const TRAIL: usize = 13;

simple_enum!(BubbleKind { Shares => "Share prices", Homes => "House prices" });
simple_enum!(
    /// How closely the state watches what banks lend and to whom.
    BankSupervision { Light => "Light", Ordinary => "Ordinary", Strict => "Strict" }
);
impl BankSupervision {
    /// Heat a month, and yearly income in ten-thousandths of GDP.
    fn pull(self) -> i32 {
        [12, -4, -22][self as usize]
    }
    fn income(self) -> i32 {
        [3, 0, -4][self as usize]
    }
    /// Share of a crash's damage that gets through, in percent.
    fn damage(self) -> i32 {
        [115, 100, 60][self as usize]
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PriceBubble {
    /// 0 to 1000.
    pub heat: i32,
    /// A warning has been given and prices have not calmed down since.
    pub warned: bool,
    /// Last crash.
    pub burst: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BubbleRecord {
    pub shares: PriceBubble,
    pub homes: PriceBubble,
    pub supervision: BankSupervision,
    pub levy: bool,
    /// First day the rules may change again.
    pub settled_until: CampaignDay,
    /// Levels of electronics and services, and of all industry, month by month.
    pub trail: Vec<(i32, i32)>,
}
impl BubbleRecord {
    /// Authored estimate of how far prices had run at the start.
    fn opening(id: &CountryId) -> Self {
        let shares = match id.0.as_str() {
            "USA" => 420,
            "GBR" | "DEU" | "FRA" | "KOR" | "FIN" | "CAN" => 340,
            "JPN" => 150,
            _ => 100,
        };
        let homes = match id.0.as_str() {
            "USA" | "GBR" => 200,
            "JPN" => 50,
            _ => 150,
        };
        let at = |heat| PriceBubble {
            heat,
            ..PriceBubble::default()
        };
        Self {
            shares: at(shares),
            homes: at(homes),
            supervision: if id.0 == "USA" {
                BankSupervision::Light
            } else {
                BankSupervision::Ordinary
            },
            levy: false,
            settled_until: CampaignDay::new(0),
            trail: vec![],
        }
    }
    pub fn of(&self, kind: BubbleKind) -> &PriceBubble {
        match kind {
            BubbleKind::Shares => &self.shares,
            BubbleKind::Homes => &self.homes,
        }
    }
    fn of_mut(&mut self, kind: BubbleKind) -> &mut PriceBubble {
        match kind {
            BubbleKind::Shares => &mut self.shares,
            BubbleKind::Homes => &mut self.homes,
        }
    }
    fn hottest(&self) -> i32 {
        self.shares.heat.max(self.homes.heat)
    }
}
/// The figures of the economy that bubbles read, all in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BubbleFigures {
    /// Central bank rate above (or below) what present prices call for, in basis points.
    pub stance: i32,
    pub climate: CreditClimate,
    /// Growth over the last year in percent: electronics and services, then all industry.
    pub growth: (i32, i32),
    /// A technology boom, a building boom.
    pub booms: (bool, bool),
    pub economy: Statute,
    pub land: Statute,
}
/// The word for a bubble of this size.
pub fn bubble_word(heat: i32) -> &'static str {
    match heat {
        ..=299 => "Calm",
        300..BUBBLE_WARNING => "Rising fast",
        BUBBLE_WARNING..BUBBLE_DANGER => "Overheated",
        _ => "At risk of a crash",
    }
}
/// Chance of a crash this month, in percent.
fn crash_chance(heat: i32, stance: i32) -> i32 {
    if heat < BUBBLE_DANGER {
        0
    } else {
        2 + (heat - BUBBLE_DANGER) / 50 + if stance >= 150 { 5 } else { 0 }
    }
}
/// What an answer does to prices: chain, step, option, kind, then heat if it works and if
/// it does not.
const ANSWERS: &[(&str, &str, usize, BubbleKind, i32, i32)] = &[
    ("world_boom", "bubble", 0, BubbleKind::Shares, -300, -120),
    ("world_boom", "bubble", 1, BubbleKind::Shares, 150, 150),
    ("world_boom", "bubble", 3, BubbleKind::Shares, -60, -60),
    ("homes_warning", "loans", 0, BubbleKind::Homes, -300, -300),
    ("homes_warning", "loans", 1, BubbleKind::Homes, -180, -180),
    ("homes_warning", "loans", 2, BubbleKind::Homes, 120, 120),
    ("homes_warning", "review", 0, BubbleKind::Homes, -140, -140),
    ("homes_warning", "review", 2, BubbleKind::Homes, 90, 90),
];
fn answer_heat(chain: &str, step: &str, option: usize) -> Option<(BubbleKind, i32, i32)> {
    ANSWERS
        .iter()
        .find(|a| a.0 == chain && a.1 == step && a.2 == option)
        .map(|a| (a.3, a.4, a.5))
}
/// Chains that the monthly lot never starts: a bubble starts the first three. The others
/// told of disasters by lot; the shocks of the world itself have taken their place, and
/// only campaigns that were living through one still finish it.
pub(super) fn waits_for_a_bubble(chain: &str) -> bool {
    matches!(
        chain,
        "world_crash"
            | "share_crash"
            | "homes_warning"
            | "world_fever"
            | "world_wave"
            | "any_river"
    )
}

impl World {
    /// Read-only record of a government's share and house prices.
    pub fn price_bubbles(&self, id: &CountryId) -> BubbleRecord {
        self.st()
            .stories
            .bubbles
            .get(id)
            .cloned()
            .unwrap_or_else(|| BubbleRecord::opening(id))
    }
    fn bubbles_mut(&mut self, id: &CountryId) -> &mut BubbleRecord {
        (self.st_mut().stories.bubbles)
            .entry(id.clone())
            .or_insert_with(|| BubbleRecord::opening(id))
    }
    /// The only place that reads the economy for a bubble.
    pub(super) fn bubble_figures(&self, id: &CountryId) -> BubbleFigures {
        let p = self.public_finance(id).expect("public finance");
        let trail = self.price_bubbles(id).trail;
        let grown = |now: i32, then: i32| (now - then) * 100 / then.max(1);
        let growth = match (trail.first(), trail.last()) {
            (Some(a), Some(b)) => (grown(b.0, a.0), grown(b.1, a.1)),
            _ => (0, 0),
        };
        let day = self.day;
        let boom = |shock| {
            (self.st().industry.events)
                .iter()
                .any(|e| e.shock == shock && e.starts <= day && e.ends > day)
        };
        let polity = self.polity_of(id);
        BubbleFigures {
            stance: p.bank.rate - NEUTRAL_RATE - (p.expected_inflation - ORDINARY_INFLATION) / 2,
            climate: self.finance_state().expect("public finance").climate,
            growth,
            booms: (boom(Shock::TechBoom), boom(Shock::BuildingBoom)),
            economy: polity.law(LawCategory::Economy),
            land: polity.law(LawCategory::Land),
        }
    }
    /// What moves prices each month, with reasons; the sum is the change in heat.
    pub fn bubble_parts(&self, id: &CountryId, kind: BubbleKind) -> Vec<(String, i32)> {
        let f = self.bubble_figures(id);
        let r = self.price_bubbles(id);
        let b = r.of(kind);
        let homes = kind == BubbleKind::Homes;
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add(
            if f.stance < 0 {
                "Low central bank rate"
            } else {
                "High central bank rate"
            },
            (-f.stance / 5).clamp(-40, 40),
        );
        add(
            match f.climate {
                CreditClimate::Easy => "Lenders look for borrowers",
                _ => "Lenders hold back",
            },
            match f.climate {
                CreditClimate::Easy => 10,
                CreditClimate::Normal => 0,
                CreditClimate::Tight => -12,
                CreditClimate::Crunch => -30,
            },
        );
        if homes {
            add("Growth of the economy", f.growth.1.clamp(-10, 12));
            add("Building boom", if f.booms.1 { 15 } else { 0 });
            add(
                f.land.label(),
                match f.land {
                    Statute::LandMarket => 6,
                    Statute::PublicHousing => -10,
                    Statute::StateLand => -15,
                    _ => 0,
                },
            );
        } else {
            add(
                "Growth of electronics and services",
                (f.growth.0 * 2).clamp(-10, 25),
            );
            add("Technology boom", if f.booms.0 { 15 } else { 0 });
        }
        add(
            &format!("{} supervision of banks", r.supervision.label()),
            r.supervision.pull(),
        );
        add(
            f.economy.label(),
            match f.economy {
                Statute::FreeMarket => 6,
                Statute::GuidedMarket => -8,
                Statute::CommandEconomy => -40,
                _ => -3,
            },
        );
        add(LEVY_SOURCE, if r.levy { -12 } else { 0 });
        add("Buyers find prices too high", -(b.heat / 40));
        if b.burst
            .is_some_and(|d| self.day.units() - d.units() < BUBBLE_MEMORY_DAYS)
        {
            add("Memory of the last crash", -15);
        }
        out.sort_by_key(|(_, v)| -v.abs());
        out
    }
    /// Chance of a crash in the coming month, in percent.
    pub fn bubble_risk(&self, id: &CountryId, kind: BubbleKind) -> i32 {
        crash_chance(
            self.price_bubbles(id).of(kind).heat,
            self.bubble_figures(id).stance,
        )
    }
    /// A crash has happened here, or a warning of one is in force.
    pub(in crate::strategy) fn bubble_felt(&self, id: &CountryId) -> bool {
        let r = self.price_bubbles(id);
        [r.shares, r.homes]
            .iter()
            .any(|b| b.warned || b.burst.is_some())
    }
    /// Whether lenders anywhere of weight have reason to panic. Without it credit grows
    /// tight, but does not dry up.
    pub(in crate::strategy) fn bubble_waits(&self, content: &Content) -> bool {
        (self.st().stories.bubbles.iter())
            .any(|(id, r)| r.hottest() >= BUBBLE_DANGER && self.world_weight(content, id) >= 10)
    }
    /// Share of the powers' output, in percent.
    fn world_weight(&self, content: &Content, id: &CountryId) -> i32 {
        let all: i64 = self.st().nations.keys().map(|c| gdp(content, c)).sum();
        (i128::from(gdp(content, id)) * 100 / i128::from(all.max(1))) as i32
    }
    /// How much of a crash in one country reaches another, in percent.
    fn bubble_exposure(&self, content: &Content, from: &CountryId, to: &CountryId) -> i32 {
        if self.st().at_war(from, to) {
            return 0;
        }
        let pact = self.st().has_pact(from, to, Pact::Trade);
        let shared = (self.finance_state())
            .and_then(|f| f.currency_union.as_ref())
            .is_some_and(|u| u.members.contains(from) && u.members.contains(to));
        let closed = self.polity_of(to).law(LawCategory::Economy) == Statute::CommandEconomy;
        let open = self.world_weight(content, from) * 3 / 2
            + if pact { 10 } else { 0 }
            + if shared { 10 } else { 0 };
        (if closed { open / 3 } else { open }).min(60)
    }

    // ---- The month ---------------------------------------------------------------

    pub(super) fn bubbles_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let levels = self.st().industry.nations[id].levels;
            let tech = levels[Good::Electronics.index()] + levels[Good::Services.index()];
            let all = levels.iter().sum();
            let r = self.bubbles_mut(id);
            r.trail.push((tech, all));
            if r.trail.len() > TRAIL {
                r.trail.remove(0);
            }
            self.bubble_rules_apply(id);
            for kind in BubbleKind::ALL {
                self.bubble_month(content, id, *kind);
            }
            if id != &self.player {
                self.ai_bubbles(content, id);
            }
        }
    }
    fn bubble_month(&mut self, content: &Content, id: &CountryId, kind: BubbleKind) {
        let change: i32 = self.bubble_parts(id, kind).iter().map(|p| p.1).sum();
        let b = self.bubbles_mut(id).of_mut(kind);
        b.heat = (b.heat + change).clamp(0, 1000);
        let (heat, warned) = (b.heat, b.warned);
        if warned && heat < BUBBLE_CALM {
            self.bubbles_mut(id).of_mut(kind).warned = false;
        } else if !warned && heat >= BUBBLE_WARNING {
            self.bubble_warns(content, id, kind);
        }
        let key = format!("bubble:{}:{}", kind.label(), id.0);
        if self.roll(&key, 100) < self.bubble_risk(id, kind) {
            self.bubble_bursts(content, id, kind);
        }
    }
    fn bubble_warns(&mut self, content: &Content, id: &CountryId, kind: BubbleKind) {
        self.bubbles_mut(id).of_mut(kind).warned = true;
        let causes: Vec<String> = (self.bubble_parts(id, kind).iter())
            .filter(|(_, v)| *v > 0)
            .take(2)
            .map(|(l, _)| l.to_lowercase())
            .collect();
        let why = if causes.is_empty() {
            String::new()
        } else {
            format!(" Main causes: {}.", causes.join(", "))
        };
        let what = kind.label().to_lowercase();
        self.event(
            id,
            id == &self.player,
            format!("The central bank warns that {what} have risen too fast.{why}"),
        );
        if self.world_weight(content, id) >= 10 {
            let place = name(content, id);
            self.world_news(
                &[id],
                &format!("the central bank of {place} warns that {what} have risen too fast."),
            );
        }
        match kind {
            BubbleKind::Shares => self.bubble_story(id, "world_boom", "bubble"),
            BubbleKind::Homes => self.bubble_story(id, "homes_warning", "loans"),
        }
    }
    /// Start a chain at one of its steps, or move a running one there.
    fn bubble_story(&mut self, id: &CountryId, chain: &str, step: &str) {
        let day = self.day;
        let found = find_chain(chain).expect("bubble story");
        let runs = |w: &Self| {
            w.ledger(id)
                .and_then(|l| l.runs.iter().position(|r| r.chain == chain))
        };
        if runs(self).is_none() {
            self.begin(id, found, 0, None);
        }
        let at = runs(self).expect("a story just begun");
        if self.ledger(id).is_some_and(|l| l.runs[at].step != step) {
            self.withdraw_card(id, chain);
        }
        let r = &mut self.ledger_mut(id).runs[at];
        if r.step != step {
            r.step = step.into();
            r.chapter = r.chapter.saturating_add(1);
        }
        r.due = day;
    }
    /// A card about prices that have calmed down in the meantime has nothing to say.
    pub(super) fn bubble_passed(&self, id: &CountryId, chain: &str, step: &str) -> bool {
        let r = self.price_bubbles(id);
        match (chain, step) {
            ("world_boom", "bubble") => r.shares.heat < BUBBLE_CALM,
            ("homes_warning", "loans") => r.homes.heat < BUBBLE_CALM,
            _ => false,
        }
    }

    // ---- The crash ---------------------------------------------------------------

    fn bubble_bursts(&mut self, content: &Content, first: &CountryId, kind: BubbleKind) {
        let day = self.day;
        let homes = kind == BubbleKind::Homes;
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        let mut waiting = vec![first.clone()];
        let mut fallen: BTreeSet<CountryId> = BTreeSet::new();
        let mut loss: BTreeMap<CountryId, i32> = BTreeMap::new();
        while let Some(id) = waiting.pop() {
            if !fallen.insert(id.clone()) {
                continue;
            }
            let r = self.price_bubbles(&id);
            let hit = r.of(kind).heat / 10 * r.supervision.damage() / 100;
            *loss.entry(id.clone()).or_default() += hit;
            for other in ids.iter().filter(|c| *c != &id && !fallen.contains(*c)) {
                let reach = self.bubble_exposure(content, &id, other);
                let theirs = self.price_bubbles(other);
                *loss.entry(other.clone()).or_default() +=
                    hit * reach * theirs.supervision.damage() / 10_000;
                // Fear spreads to whoever stands on the same ground.
                let key = format!("bubble:spreads:{}:{}", id.0, other.0);
                if theirs.of(kind).heat >= BUBBLE_DANGER && self.roll(&key, 100) < reach * 2 {
                    waiting.push(other.clone());
                }
            }
        }
        let source = if homes {
            "Fall in house prices and bank losses"
        } else {
            "Fall in share prices"
        };
        for (id, hit) in &loss {
            let own = fallen.contains(id);
            let hit = (*hit).min(110);
            let income = -(hit * if homes { 28 } else { 16 } / 100);
            if income <= -2 {
                self.apply_story(
                    content,
                    id,
                    &[Fx::For(EffectKind::Income, income, 720)],
                    source,
                    false,
                );
            }
            if own {
                let r = self.bubbles_mut(id);
                let b = r.of_mut(kind);
                b.heat /= 4;
                b.warned = false;
                b.burst = Some(day);
                if homes {
                    r.shares.heat = (r.shares.heat - 200).max(0);
                }
                self.apply_story(
                    content,
                    id,
                    &[
                        Fx::Now(EffectKind::Approval, -(hit / 20)),
                        Fx::Mood(GroupKind::Business, -(hit / 12)),
                        Fx::People(SocialGroup::Clerks, -(hit / 20)),
                    ],
                    source,
                    false,
                );
                self.event(
                    id,
                    id == &self.player,
                    if homes {
                        "House prices fall sharply, and banks report heavy losses on home loans."
                    } else {
                        "Share prices collapse after a long rise."
                    },
                );
            }
            if homes && (own || hit >= 12) {
                self.bubble_story(id, "world_crash", "bank");
            } else if !homes && own {
                self.bubble_story(id, "share_crash", "fall");
            }
        }
        let weight: i32 = fallen.iter().map(|c| self.world_weight(content, c)).sum();
        if weight < 10 {
            return;
        }
        let names: Vec<String> = fallen.iter().map(|c| name(content, c)).collect();
        let fell: Vec<&CountryId> = fallen.iter().collect();
        self.world_news(
            &fell,
            &format!(
                "{} collapse in {}. Trading partners lose orders.",
                kind.label().to_lowercase(),
                names.join(", ")
            ),
        );
        let state = self.st_mut();
        if homes {
            state.stories.world.insert("world_crash".into(), day);
            state.finance.climate = CreditClimate::Crunch;
            state.finance.climate_until = CampaignDay::new(day.units() + 360);
            state.finance.panic = (state.finance.panic + 30).min(100);
            self.story_market(Shock::CreditSqueeze, 20, None);
        } else if matches!(
            state.finance.climate,
            CreditClimate::Easy | CreditClimate::Normal
        ) {
            state.finance.climate = CreditClimate::Tight;
            state.finance.climate_until = CampaignDay::new(day.units() + 360);
        }
    }

    // ---- What a government can do ---------------------------------------------------

    /// The effect of an answer on prices, for the card.
    pub(super) fn bubble_tag(&self, chain: &str, step: &str, option: usize) -> Option<StoryTag> {
        let (kind, good, bad) = answer_heat(chain, step, option)?;
        let what = match kind {
            BubbleKind::Shares => "overheating of share prices",
            BubbleKind::Homes => "overheating of house prices",
        };
        let sign = |v: i32| format!("{}{}", if v < 0 { "−" } else { "+" }, v.abs() / 10);
        Some(StoryTag {
            icon: "chart",
            text: if good == bad {
                format!("{} {what}", sign(good))
            } else {
                format!("{} {what} if it works, {} if not", sign(good), sign(bad))
            },
            tone: -good.signum(),
        })
    }
    pub(super) fn bubble_answer(
        &mut self,
        id: &CountryId,
        (chain, step): (&str, &str),
        option: usize,
        won: bool,
    ) {
        if let Some((kind, good, bad)) = answer_heat(chain, step, option) {
            let b = self.bubbles_mut(id).of_mut(kind);
            b.heat = (b.heat + if won { good } else { bad }).clamp(0, 1000);
        }
    }
    /// Terms of new rules for banks and markets.
    pub(in crate::strategy) fn supervision_terms(
        &self,
        content: &Content,
        id: &CountryId,
        level: BankSupervision,
        levy: bool,
        q: &mut Quote,
    ) -> Result<(), String> {
        let r = self.price_bubbles(id);
        if level == r.supervision && levy == r.levy {
            return Err("Those rules are already in force.".into());
        }
        if r.settled_until > self.day {
            return Err(format!(
                "Banks are still adapting to the last change. New rules are possible from {}.",
                spelled(r.settled_until)
            ));
        }
        q.influence = 10;
        let yearly = |v: i32| match v {
            0 => "unchanged".to_string(),
            v => format!(
                "{}{} a year",
                if v < 0 { "−" } else { "+" },
                money_text(bps(content, id, v.abs()))
            ),
        };
        if level != r.supervision {
            q.lines.push(format!(
                "{} supervision: pressure on share and house prices {} a month, income {}",
                level.label(),
                heat_text(level.pull()),
                yearly(level.income())
            ));
            if level == BankSupervision::Strict {
                q.lines
                    .push("Banks lose about 40% less in a crash".to_string());
            }
        }
        if levy != r.levy {
            q.lines.push(if levy {
                format!(
                    "Levy: pressure on share and house prices −1.2 a month, income {}",
                    yearly(LEVY_YIELD)
                )
            } else {
                "The levy ends: its brake on prices and its income are lost".into()
            });
        }
        q.lines.push(
            match strictness(level, levy) - strictness(r.supervision, r.levy) {
                1.. => "Business resents it for a year and a half".into(),
                0 => "Business is divided".into(),
                _ => "Business welcomes it".into(),
            },
        );
        q.lines.push("The rules then stand for half a year".into());
        Ok(())
    }
    pub(in crate::strategy) fn supervision_apply(
        &mut self,
        id: &CountryId,
        level: BankSupervision,
        levy: bool,
    ) {
        let until = CampaignDay::new(self.day.units() + SUPERVISION_REST_DAYS);
        let r = self.bubbles_mut(id);
        let change = strictness(level, levy) - strictness(r.supervision, r.levy);
        r.supervision = level;
        r.levy = levy;
        r.settled_until = until;
        self.bubble_rules_apply(id);
        if change != 0 {
            self.group_remember(
                id,
                MemoryTopic::Group(GroupKind::Business),
                (-change * 4).clamp(-8, 6),
                STORY_MEMORY_DAYS,
                "Rules for banks and markets",
            );
        }
        self.event(
            id,
            false,
            format!(
                "New rules for banks: {} supervision, {} levy on share and property deals.",
                level.label().to_lowercase(),
                if levy { "with a" } else { "no" }
            ),
        );
    }
    /// The running cost of strict rules and the yield of the levy.
    fn bubble_rules_apply(&mut self, id: &CountryId) {
        let r = self.price_bubbles(id);
        let n = self.nation_mut(id);
        n.set_modifier(
            SUPERVISION_SOURCE,
            EffectKind::Income,
            r.supervision.income(),
        );
        n.set_modifier(
            LEVY_SOURCE,
            EffectKind::Income,
            if r.levy { LEVY_YIELD } else { 0 },
        );
    }
    /// Governments run by the computer read the same warnings; able ones act on them.
    fn ai_bubbles(&mut self, content: &Content, id: &CountryId) {
        let r = self.price_bubbles(id);
        let able = self.countries[id].administration / 4;
        let (level, levy) = if r.hottest() >= BUBBLE_WARNING {
            match r.supervision {
                BankSupervision::Light if self.ai_chance(id, "supervise", able) => {
                    (BankSupervision::Ordinary, r.levy)
                }
                BankSupervision::Ordinary if self.ai_chance(id, "supervise", able / 2) => {
                    (BankSupervision::Strict, r.levy)
                }
                BankSupervision::Strict if self.ai_chance(id, "levy", able / 2) => {
                    (BankSupervision::Strict, true)
                }
                _ => return,
            }
        } else if r.hottest() < 150
            && strictness(r.supervision, r.levy) > 1
            && self.ai_chance(id, "supervise", 4)
        {
            (BankSupervision::Ordinary, false)
        } else {
            return;
        };
        self.ai_order(
            content,
            id,
            StrategyAction::Finance(FinanceOrder::Supervise { level, levy }),
        );
    }
    pub(super) fn bubbles_validate(&self) -> Result<(), String> {
        let state = self.st();
        for (id, r) in &state.stories.bubbles {
            let sound = |b: &PriceBubble| {
                (0..=1000).contains(&b.heat) && b.burst.is_none_or(|d| d <= self.day)
            };
            if !state.nations.contains_key(id)
                || !sound(&r.shares)
                || !sound(&r.homes)
                || r.trail.len() > TRAIL
                || r.trail.iter().any(|t| t.0 < 0 || t.1 < 0)
            {
                return Err(format!("Invalid stories: prices in {}", id.0));
            }
        }
        Ok(())
    }
}
/// How much the rules hold back, for the mood of business.
fn strictness(level: BankSupervision, levy: bool) -> i32 {
    level as i32 + i32::from(levy)
}
/// Heat on the scale of 100 the player sees: −22 is "−2.2".
pub fn heat_text(v: i32) -> String {
    let sign = if v < 0 { "−" } else { "+" };
    format!("{sign}{}.{}", v.abs() / 10, v.abs() % 10)
}
#[cfg(test)]
#[path = "bubble_tests.rs"]
mod tests;
