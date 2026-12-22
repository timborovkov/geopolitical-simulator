//! Negotiated treaties: articles on both sides, explained answers and counter-offers.
use super::super::views::{bps, gdp, name, scale, target_name};
use super::*;

pub const MAX_ARTICLES: usize = 4;
pub const MAX_TREATIES: usize = 8;
pub const TREATIES_PER_PAIR: usize = 2;
/// A treaty can be renewed in its final months.
pub const RENEWAL_DAYS: u32 = 180;
/// Powers with energy to sell in 2000; others qualify by building capacity.
const ENERGY_EXPORTERS: [&str; 6] = ["GBR", "IRN", "MMR", "RUS", "SAU", "ZAF"];

/// One promise in a treaty, made by the government on whose side it is listed.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TreatyArticle {
    TradeAccess,
    MilitaryTransit,
    BasingRights,
    Investment,
    TechnologySharing,
    ArmsSales,
    EnergySupply,
    DebtRelief,
    /// Stay out of one regional state.
    NonInterference {
        state: String,
    },
    /// Accept the other side's leading role in one regional state.
    SphereRecognition {
        state: String,
    },
    JointResearch,
    /// Hand over the other government's exiled opponents.
    Extradition,
    /// Loosen political controls at home.
    PoliticalReform,
    /// Vote with the other side in the world council.
    CouncilSupport,
    /// Owe the other side a favour.
    Favour,
    /// A single payment, in three sizes.
    Cash {
        size: i32,
    },
}
impl TreatyArticle {
    /// Every article that does not name a regional state.
    pub const GENERAL: [Self; 16] = [
        Self::TradeAccess,
        Self::Investment,
        Self::TechnologySharing,
        Self::JointResearch,
        Self::EnergySupply,
        Self::ArmsSales,
        Self::MilitaryTransit,
        Self::BasingRights,
        Self::DebtRelief,
        Self::CouncilSupport,
        Self::Extradition,
        Self::PoliticalReform,
        Self::Favour,
        Self::Cash { size: 1 },
        Self::Cash { size: 2 },
        Self::Cash { size: 3 },
    ];
    pub fn label(&self) -> &'static str {
        match self {
            Self::TradeAccess => "Trade access",
            Self::MilitaryTransit => "Military transit",
            Self::BasingRights => "Basing rights",
            Self::Investment => "Investment",
            Self::TechnologySharing => "Technology sharing",
            Self::ArmsSales => "Arms sales",
            Self::EnergySupply => "Energy supply",
            Self::DebtRelief => "Debt relief",
            Self::NonInterference { .. } => "Non-interference",
            Self::SphereRecognition { .. } => "Recognition of a sphere",
            Self::JointResearch => "Joint research",
            Self::Extradition => "Extradition of dissidents",
            Self::PoliticalReform => "Political reform",
            Self::CouncilSupport => "Council support",
            Self::Favour => "A favour owed",
            Self::Cash { size: 1 } => "Modest payment",
            Self::Cash { size: 2 } => "Large payment",
            Self::Cash { .. } => "Very large payment",
        }
    }
    /// What cannot be read from its effects.
    fn about(&self) -> Option<&'static str> {
        Some(match self {
            Self::MilitaryTransit => "Troops may cross the giver's territory.",
            Self::BasingRights => "Foreign forces are stationed with the giver.",
            Self::ArmsSales => "Friends who dislike the buyer will object.",
            Self::DebtRelief => "Cancels part of what the taker owes.",
            Self::NonInterference { .. } => "The giver withdraws its envoys and stays out.",
            Self::SphereRecognition { .. } => {
                "The giver stays out and the taker gains 10% influence at once."
            }
            Self::Extradition => "The giver hands over people the taker wants back.",
            Self::PoliticalReform => "The giver loosens its grip at home. Hard to win.",
            Self::CouncilSupport => {
                "The giver votes with the taker's motions in the world council."
            }
            Self::Favour => "Callable once, for a treaty, a vote or a crisis.",
            _ => return None,
        })
    }
    /// Same promise, ignoring the size of a payment.
    fn kind(&self) -> std::mem::Discriminant<Self> {
        std::mem::discriminant(self)
    }
    /// Settled on signature instead of running for the treaty's term.
    pub fn immediate(&self) -> bool {
        matches!(self, Self::DebtRelief | Self::Favour | Self::Cash { .. })
    }
    pub fn place(&self) -> Option<&str> {
        match self {
            Self::NonInterference { state } | Self::SphereRecognition { state } => Some(state),
            _ => None,
        }
    }
    pub(super) fn known(&self, state: &StrategyState) -> bool {
        match self {
            Self::NonInterference { state: s } | Self::SphereRecognition { state: s } => {
                state.minors.contains_key(s)
            }
            Self::Cash { size } => (1..=3).contains(size),
            _ => true,
        }
    }
}
pub fn article_text(content: &Content, article: &TreatyArticle) -> String {
    match article.place() {
        Some(state) => format!("{}: {}", article.label(), target_name(content, state)),
        None => article.label().into(),
    }
}
/// A deal as the proposing government writes it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TreatyDraft {
    pub give: Vec<TreatyArticle>,
    pub want: Vec<TreatyArticle>,
    pub years: u32,
    /// Call in a favour the other side owes.
    #[serde(default)]
    pub favour: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Treaty {
    pub id: u64,
    pub a: CountryId,
    pub b: CountryId,
    pub a_gives: Vec<TreatyArticle>,
    pub b_gives: Vec<TreatyArticle>,
    pub signed: CampaignDay,
    pub expires: CampaignDay,
    pub years: u32,
    /// Signed under pressure; ending it costs less trust.
    #[serde(default)]
    pub imposed: bool,
}
impl Treaty {
    pub fn binds(&self, id: &CountryId) -> bool {
        &self.a == id || &self.b == id
    }
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.a == id { &self.b } else { &self.a }
    }
    /// What a signatory promised.
    pub fn gives(&self, id: &CountryId) -> &[TreatyArticle] {
        if &self.a == id {
            &self.a_gives
        } else {
            &self.b_gives
        }
    }
    pub fn receives(&self, id: &CountryId) -> &[TreatyArticle] {
        self.gives(self.other(id))
    }
}
type Effects = Vec<(EffectKind, i32)>;

impl World {
    /// Lasting effects of one article on the giver and on the receiver.
    pub fn article_effects(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
    ) -> (Effects, Effects) {
        use EffectKind as E;
        use TreatyArticle as A;
        // Square roots of the two economies set how much each can matter to the other.
        let (g, t) = (scale(content, giver).max(1), scale(content, taker).max(1));
        let to_taker = |base: i64, low: i64, high: i64| (base * g / t).clamp(low, high) as i32;
        let to_giver = |base: i64, low: i64, high: i64| (base * t / g).clamp(low, high) as i32;
        match article {
            A::TradeAccess => (
                vec![(E::Income, -to_giver(2, 1, 4))],
                vec![(E::Income, to_taker(8, 1, 12))],
            ),
            A::MilitaryTransit => (vec![(E::InfluenceGain, -3)], vec![(E::Combat, 3)]),
            A::BasingRights => (
                vec![(E::PublicMood, -2), (E::Income, to_giver(4, 1, 8))],
                vec![(E::InfluenceGain, 7), (E::Combat, 2)],
            ),
            A::Investment => (
                vec![(E::Income, -to_giver(4, 1, 8))],
                vec![(E::Income, to_taker(9, 2, 16))],
            ),
            A::TechnologySharing => (
                vec![(E::Income, -2)],
                vec![(E::Procurement, 5), (E::Income, to_taker(5, 2, 8))],
            ),
            A::ArmsSales => (
                vec![(E::Income, to_giver(5, 1, 7))],
                vec![(E::Combat, 4), (E::Procurement, 3), (E::Income, -3)],
            ),
            A::EnergySupply => (
                vec![(E::Income, to_giver(4, 1, 8))],
                vec![(E::Income, 3), (E::PublicMood, 1)],
            ),
            A::JointResearch => (
                vec![(E::Income, 3), (E::Procurement, 2)],
                vec![(E::Income, 3), (E::Procurement, 2)],
            ),
            A::Extradition => (vec![], vec![(E::Covert, 6)]),
            A::PoliticalReform => (vec![(E::PublicMood, 1)], vec![(E::InfluenceGain, 4)]),
            A::DebtRelief
            | A::NonInterference { .. }
            | A::SphereRecognition { .. }
            | A::CouncilSupport
            | A::Favour
            | A::Cash { .. } => (vec![], vec![]),
        }
    }
    /// Millions that change hands when the article is signed.
    pub fn article_cash(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
    ) -> i64 {
        match article {
            TreatyArticle::Cash { size } => {
                bps(content, giver, 12 * size).min(bps(content, taker, 60 * size))
            }
            TreatyArticle::DebtRelief => bps(content, giver, 10)
                .min(bps(content, taker, 90))
                .min(self.countries[taker].debt.0 / 8),
            _ => 0,
        }
    }
    /// Total payable at signature by the drafting side and by the other side.
    pub(super) fn treaty_cash(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> (i64, i64) {
        let sum = |giver: &CountryId, taker: &CountryId, list: &[TreatyArticle]| {
            list.iter()
                .map(|x| self.article_cash(content, giver, taker, x))
                .sum()
        };
        (sum(from, to, &draft.give), sum(to, from, &draft.want))
    }
    /// Treaty effects add up for a government but never without limit.
    pub(super) fn treaty_effects(
        &self,
        content: &Content,
        id: &CountryId,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        use EffectKind as E;
        let mut sums: BTreeMap<EffectKind, i32> = BTreeMap::new();
        for t in self.sc().treaties.iter().filter(|t| t.binds(id)) {
            let other = t.other(id);
            // Every text needs a desk to look after it.
            *sums.entry(E::InfluenceGain).or_insert(0) -= 3;
            for x in t.gives(id) {
                for (k, v) in self.article_effects(content, id, other, x).0 {
                    *sums.entry(k).or_insert(0) += v;
                }
            }
            for x in t.receives(id) {
                for (k, v) in self.article_effects(content, other, id, x).1 {
                    *sums.entry(k).or_insert(0) += v;
                }
            }
        }
        for (kind, v) in sums {
            let cap = match kind {
                E::Income => 45,
                E::InfluenceGain => 30,
                E::PublicMood => 3,
                _ => 12,
            };
            wanted.push(("Treaties in force", kind, v.clamp(-cap, cap)));
        }
    }
    /// Why an article cannot be promised by this giver to this taker.
    pub fn article_legal(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
    ) -> Result<(), String> {
        use TreatyArticle as A;
        let state = self.st();
        let who = name(content, giver);
        if !article.known(state) {
            return Err("Unknown treaty article.".into());
        }
        if !article.immediate()
            && self.sc().treaties_between(giver, taker).any(|t| {
                t.gives(giver)
                    .iter()
                    .any(|x| x == article || x.place().is_none() && x.kind() == article.kind())
            })
        {
            return Err(format!("{who} already promises this in a treaty in force."));
        }
        match article {
            A::EnergySupply => {
                if !ENERGY_EXPORTERS.contains(&giver.0.as_str())
                    && self.countries[giver].energy_capacity < 130
                {
                    return Err(format!(
                        "{who} has no energy to spare (130 capacity needed)."
                    ));
                }
            }
            A::Favour if self.sc().esteem(taker, giver).favours >= FAVOUR_CAP => {
                return Err(format!(
                    "{} already owes as many favours as anyone would believe.",
                    name(content, giver)
                ));
            }
            A::DebtRelief => {
                if self.article_cash(content, giver, taker, article) <= 0 {
                    return Err(format!(
                        "{} has no debt worth relieving.",
                        name(content, taker)
                    ));
                }
            }
            A::PoliticalReform => {
                if self.is_competitive(content, giver) {
                    return Err(format!("{who} already holds contested elections."));
                }
            }
            A::NonInterference { state } | A::SphereRecognition { state } => {
                let place = target_name(content, state);
                if self.share_in(giver, state) < 5 {
                    return Err(format!("{who} has no stake in {place} to give up."));
                }
                if matches!(article, A::SphereRecognition { .. })
                    && self.share_in(taker, state) < 15
                {
                    return Err(format!(
                        "{} needs 15% influence in {place} first.",
                        name(content, taker)
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }
    /// Legality of a whole draft written by `from`.
    pub(super) fn treaty_legal(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, to);
        if draft.give.is_empty() && draft.want.is_empty() {
            return Err("Put at least one article on the table.".into());
        }
        if draft.give.len() > MAX_ARTICLES || draft.want.len() > MAX_ARTICLES {
            return Err(format!("At most {MAX_ARTICLES} articles on each side."));
        }
        if !(1..=10).contains(&draft.years) {
            return Err("A treaty runs for one to ten years.".into());
        }
        if state.at_war(from, to) {
            return Err(format!("You are at war with {them}."));
        }
        if state.has_pact(from, to, Pact::Sanctions) {
            return Err("Sanctions stand in the way; they must be lifted first.".into());
        }
        if self
            .sc()
            .crises
            .iter()
            .any(|c| c.leads(from).is_some() && c.leads(to).is_some())
        {
            return Err("No treaties while you face each other in a crisis.".into());
        }
        if self.sc().treaties_between(from, to).count() >= TREATIES_PER_PAIR {
            return Err(format!(
                "{TREATIES_PER_PAIR} treaties with {them} are already in force."
            ));
        }
        for id in [from, to] {
            if self.sc().treaties.iter().filter(|t| t.binds(id)).count() >= MAX_TREATIES {
                return Err(format!(
                    "{} cannot look after more than {MAX_TREATIES} treaties.",
                    name(content, id)
                ));
            }
        }
        if draft.favour && self.sc().esteem(from, to).favours == 0 {
            return Err(format!("{them} owes you no favour."));
        }
        for (giver, taker, list) in [(from, to, &draft.give), (to, from, &draft.want)] {
            for (i, x) in list.iter().enumerate() {
                self.article_legal(content, giver, taker, x)?;
                if list[..i]
                    .iter()
                    .any(|y| y.kind() == x.kind() && x.place() == y.place())
                {
                    return Err(format!("{} is listed twice.", x.label()));
                }
            }
        }
        if draft.give.contains(&TreatyArticle::JointResearch)
            && draft.want.contains(&TreatyArticle::JointResearch)
        {
            return Err("Joint research already serves both sides; list it once.".into());
        }
        Ok(())
    }
    /// Points an article is worth to one of its parties, before attitudes.
    pub fn article_points(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
        for_giver: bool,
    ) -> i32 {
        use EffectKind as E;
        use TreatyArticle as A;
        let effects = self.article_effects(content, giver, taker, article);
        let lasting: i32 = if for_giver { &effects.0 } else { &effects.1 }
            .iter()
            .map(|(k, v)| match k {
                E::Income => v * 3 / 2,
                E::PublicMood => v * 5,
                E::Combat => v * 5 / 2,
                E::Covert | E::Procurement => *v,
                _ => v * 3 / 2,
            })
            .sum();
        let state = self.st();
        let opinion = state.opinion(giver, taker);
        let weight = |code: &str| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.minor(code))
                .map_or(0, |m| m.weight)
        };
        let special = match (article, for_giver) {
            (A::TradeAccess, true) => -4,
            (A::MilitaryTransit, true) => -9 - self.temper(content, giver) / 6,
            (A::BasingRights, true) => {
                -10 - self.temper(content, giver) / 3 - if opinion < 30 { 10 } else { 0 }
            }
            (A::TechnologySharing, true) => {
                -8 - ((scale(content, giver) - scale(content, taker)) / 300).clamp(0, 8) as i32
            }
            (A::ArmsSales, true) => {
                let worries = state
                    .partners(giver, Pact::Alliance)
                    .iter()
                    .filter(|p| *p != taker && state.opinion(p, taker) <= -30)
                    .count() as i32;
                -2 - 7 * worries
            }
            (A::DebtRelief, true) => -14,
            (A::DebtRelief, false) => 20,
            (A::NonInterference { state: s }, true) => {
                -(6 + weight(s) + self.share_in(giver, s) / 4)
            }
            (A::NonInterference { state: s }, false) => 4 + weight(s) + self.share_in(taker, s) / 8,
            (A::SphereRecognition { state: s }, true) => {
                -(10 + 2 * weight(s) + self.share_in(giver, s) / 2)
            }
            (A::SphereRecognition { state: s }, false) => 10 + 2 * weight(s),
            (A::Extradition, true) => {
                if self.is_competitive(content, giver) && !self.is_competitive(content, taker) {
                    -16
                } else {
                    -5
                }
            }
            (A::Extradition, false) => {
                if self.is_competitive(content, taker) {
                    0
                } else {
                    8
                }
            }
            (A::PoliticalReform, true) => -40,
            (A::PoliticalReform, false) => {
                if self.is_competitive(content, taker) {
                    12
                } else {
                    -6
                }
            }
            (A::CouncilSupport, true) => -9,
            (A::CouncilSupport, false) => 8,
            (A::Favour, true) => -12,
            (A::Favour, false) => 11,
            (A::Cash { .. }, _) => {
                let paid = self.article_cash(content, giver, taker, article);
                let whom = if for_giver { giver } else { taker };
                let felt = (paid * 10_000 / gdp(content, whom)) as i32;
                if for_giver {
                    -(3 + felt / 2)
                } else {
                    3 + felt / 2
                }
            }
            _ => 0,
        };
        lasting + special
    }
    /// Articles `to` would most like to receive from `from`, best first.
    pub fn treaty_wishes(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
    ) -> Vec<(TreatyArticle, i32)> {
        let mut list: Vec<(TreatyArticle, i32)> = TreatyArticle::GENERAL
            .into_iter()
            .filter(|x| !matches!(x, TreatyArticle::Cash { .. }))
            .chain(
                self.contested_states(from, to)
                    .into_iter()
                    .take(1)
                    .map(|state| TreatyArticle::NonInterference { state }),
            )
            .filter(|x| self.article_legal(content, from, to, x).is_ok())
            .map(|x| {
                let v = self.article_points(content, from, to, &x, false);
                (x, v)
            })
            .filter(|(_, v)| *v > 0)
            .collect();
        list.sort_by_key(|(x, v)| (std::cmp::Reverse(*v), x.clone()));
        list
    }
    /// Regional states where both governments hold influence, most contested first.
    pub fn contested_states(&self, a: &CountryId, b: &CountryId) -> Vec<String> {
        let mut list: Vec<(i32, &String)> = self
            .st()
            .minors
            .keys()
            .map(|code| (self.share_in(a, code).min(self.share_in(b, code)), code))
            .filter(|(v, _)| *v >= 8)
            .collect();
        list.sort_by_key(|(v, code)| (std::cmp::Reverse(*v), *code));
        list.into_iter()
            .take(5)
            .map(|(_, code)| code.clone())
            .collect()
    }
    /// What one article does to the giver or the taker, in plain words.
    pub fn article_lines(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
        for_giver: bool,
    ) -> Vec<String> {
        let effects = self.article_effects(content, giver, taker, article);
        let (reader, list) = if for_giver {
            (giver, effects.0)
        } else {
            (taker, effects.1)
        };
        let mut lines: Vec<String> = list
            .into_iter()
            .filter(|(_, v)| *v != 0)
            .map(|(kind, amount)| {
                effect_text(
                    content,
                    reader,
                    &Effect {
                        kind,
                        amount,
                        days: None,
                        target: None,
                    },
                )
            })
            .collect();
        let cash = self.article_cash(content, giver, taker, article);
        if cash > 0 {
            lines.push(money_text(cash));
        }
        lines.extend(article.about().map(String::from));
        lines
    }
    /// What the drafting government gains or loses, in the same points.
    pub fn treaty_balance(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> i32 {
        draft
            .give
            .iter()
            .map(|x| self.article_points(content, from, to, x, true))
            .sum::<i32>()
            + draft
                .want
                .iter()
                .map(|x| self.article_points(content, to, from, x, false))
                .sum::<i32>()
            - if draft.favour { 11 } else { 0 }
    }
    /// The other side's answer to a draft, article by article.
    pub fn treaty_acceptance(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("Caution about new commitments", -8);
        for x in &draft.give {
            a.add(
                format!(
                    "They receive: {}",
                    article_text(content, x).to_lowercase_first()
                ),
                self.article_points(content, from, to, x, false),
            );
        }
        for x in &draft.want {
            a.add(
                format!(
                    "They promise: {}",
                    article_text(content, x).to_lowercase_first()
                ),
                self.article_points(content, to, from, x, true),
            );
        }
        if draft.give.is_empty() && !draft.want.is_empty() && !draft.favour {
            a.add("Nothing in return", -14);
        }
        let bound = self.sc().treaties.iter().filter(|t| t.binds(to)).count() as i32;
        a.add("Treaties to look after already", -6 * (bound - 2).max(0));
        a.add("Opinion of you", state.opinion(from, to) / 5);
        a.add("Trust in your word", self.trust(to, from) / 5);
        a.add("Your infamy", -(self.infamy(from) - 10).max(0) / 3);
        if self.sc().is_rival(from, to) || self.sc().is_rival(to, from) {
            a.add("Declared rivalry", -20);
        }
        if draft.years > 5 && self.trust(to, from) < 20 {
            a.add(
                "Too long a promise for so little trust",
                5 - draft.years as i32,
            );
        }
        if draft.favour {
            a.add("The favour they owe you", FAVOUR_WEIGHT);
        }
        if state.nations[to].overlord.as_ref() == Some(from) {
            a.add("You are their patron", 15);
        }
        if from == &self.player {
            match state.difficulty {
                Difficulty::Relaxed => a.add("Relaxed difficulty", 6),
                Difficulty::Standard => {}
                Difficulty::Ruthless => a.add("Ruthless difficulty", -6),
            }
        }
        a
    }
    /// The smallest change that would make them sign, cheapest for the proposer first.
    pub fn treaty_counter(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) -> Option<TreatyDraft> {
        let agreeable = |d: &TreatyDraft| {
            self.treaty_legal(content, from, to, d).is_ok()
                && self.treaty_acceptance(content, from, to, d).accepted()
                && self.treaty_cash(content, from, to, d).0
                    <= self.countries[from].available_cash().0.max(0)
        };
        let with = |d: &TreatyDraft, extra: &TreatyArticle| {
            let mut d = d.clone();
            d.give.push(extra.clone());
            d
        };
        let sweeteners: Vec<TreatyArticle> = TreatyArticle::GENERAL
            .into_iter()
            .filter(|x| {
                !draft.give.iter().any(|y| y.kind() == x.kind())
                    && self.article_legal(content, from, to, x).is_ok()
                    && self.article_points(content, from, to, x, false) > 0
            })
            .collect();
        let mut options: Vec<TreatyDraft> = vec![];
        for x in &sweeteners {
            options.push(with(draft, x));
        }
        for (i, x) in sweeteners.iter().enumerate() {
            for y in sweeteners[i + 1..].iter().filter(|y| y.kind() != x.kind()) {
                options.push(with(&with(draft, x), y));
            }
        }
        for i in 0..draft.want.len() {
            let mut less = draft.clone();
            less.want.remove(i);
            for x in &sweeteners {
                options.push(with(&less, x));
            }
            options.push(less);
        }
        options
            .into_iter()
            .filter(agreeable)
            .enumerate()
            .max_by_key(|(i, d)| {
                (
                    // Dropping what was asked for is worse than paying a little more.
                    self.treaty_balance(content, from, to, d)
                        - 6 * (draft.want.len() - d.want.len()) as i32,
                    std::cmp::Reverse(*i),
                )
            })
            .map(|(_, d)| d)
    }
    /// Plain consequences for the reader of a draft that `from` wrote. An author
    /// passes the partner and the mirrored draft to read its own side.
    pub(super) fn treaty_lines(
        &self,
        content: &Content,
        from: &CountryId,
        reader: &CountryId,
        draft: &TreatyDraft,
    ) -> Vec<String> {
        let mut lines = vec![];
        let mut sums: BTreeMap<EffectKind, i32> = BTreeMap::new();
        for x in &draft.want {
            for (k, v) in self.article_effects(content, reader, from, x).0 {
                *sums.entry(k).or_insert(0) += v;
            }
            lines.push(format!("You promise: {}", article_text(content, x)));
        }
        for x in &draft.give {
            for (k, v) in self.article_effects(content, from, reader, x).1 {
                *sums.entry(k).or_insert(0) += v;
            }
            lines.push(format!("You receive: {}", article_text(content, x)));
        }
        let (income, cost) = self.treaty_cash(content, from, reader, draft);
        if income > 0 {
            lines.push(format!("+{} at once", money_text(income)));
        }
        if cost > 0 {
            lines.push(format!("−{} at once", money_text(cost)));
        }
        for (kind, amount) in sums.into_iter().filter(|(_, v)| *v != 0) {
            lines.push(effect_text(
                content,
                reader,
                &Effect {
                    kind,
                    amount,
                    days: None,
                    target: None,
                },
            ));
        }
        lines.push(format!(
            "Runs {} year{}; breaking it early costs trust, prestige and infamy",
            draft.years,
            if draft.years == 1 { "" } else { "s" }
        ));
        lines
    }
    pub(super) fn treaty_order_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            StatecraftOrder::ProposeTreaty { target, draft } => {
                let them = self.other_power(content, actor, target)?;
                self.treaty_legal(content, actor, target, draft)?;
                if let Some(day) = self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.cooldown_until)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!("{them} will hear nothing new until {}.", date(day)));
                }
                if target == &self.player && self.sc().offers.iter().any(|o| &o.from == actor) {
                    return Err("An offer is already on the table.".into());
                }
                q.influence = 6 + 3 * (draft.give.len() + draft.want.len()) as i32;
                q.cash = Money(self.treaty_cash(content, actor, target, draft).0);
                let mirrored = TreatyDraft {
                    give: draft.want.clone(),
                    want: draft.give.clone(),
                    ..draft.clone()
                };
                q.lines = self.treaty_lines(content, target, actor, &mirrored);
                if target != &self.player {
                    q.acceptance = Some(self.treaty_acceptance(content, actor, target, draft));
                }
            }
            StatecraftOrder::BreakTreaty { treaty } => {
                let t = self
                    .sc()
                    .treaties
                    .iter()
                    .find(|t| t.id == *treaty && t.binds(actor))
                    .ok_or("That treaty is no longer in force.")?;
                let them = name(content, t.other(actor));
                q.lines = if t.imposed {
                    vec![
                        format!("−15 trust and −15 opinion with {them}"),
                        format!("+3 infamy; {them} may press its demand again"),
                    ]
                } else {
                    vec![
                        format!("−35 trust and −25 opinion with {them}"),
                        "−6 trust from everyone else".into(),
                        "+7 infamy and −5 prestige".into(),
                    ]
                };
            }
            StatecraftOrder::RenewTreaty { treaty } => {
                let t = self
                    .sc()
                    .treaties
                    .iter()
                    .find(|t| t.id == *treaty && t.binds(actor))
                    .ok_or("That treaty is no longer in force.")?;
                let opens = CampaignDay::new(t.expires.units().saturating_sub(RENEWAL_DAYS));
                if opens > self.day {
                    return Err(format!("Renewal talks open on {}.", date(opens)));
                }
                let other = t.other(actor);
                let them = name(content, other);
                if self.st().at_war(actor, other)
                    || self.st().has_pact(actor, other, Pact::Sanctions)
                {
                    return Err(format!("{them} is in no mood to renew anything."));
                }
                q.influence = 8;
                q.lines = vec![format!(
                    "Extends the treaty with {them} by {} years",
                    t.years
                )];
                if other != &self.player {
                    let lasting = |list: &[TreatyArticle]| {
                        list.iter().filter(|x| !x.immediate()).cloned().collect()
                    };
                    let mut answer = self.treaty_acceptance(
                        content,
                        actor,
                        other,
                        &TreatyDraft {
                            give: lasting(t.gives(actor)),
                            want: lasting(t.gives(other)),
                            years: t.years,
                            favour: false,
                        },
                    );
                    answer.add(
                        "The habit of a working treaty",
                        if t.imposed { -10 } else { 14 },
                    );
                    q.acceptance = Some(answer);
                }
            }
            _ => return Err("Not a treaty order.".into()),
        }
        Ok(q)
    }
    pub(super) fn apply_treaty_order(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
        quote: &Quote,
    ) {
        let me = name(content, id);
        let player = self.player.clone();
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        match order {
            StatecraftOrder::ProposeTreaty { target, draft } => {
                let them = name(content, target);
                if target == &player {
                    let expires = CampaignDay::new(self.day.units() + OFFER_DAYS);
                    let state = self.st_mut();
                    let offer = state.allocate();
                    state.statecraft.offers.push(StatecraftOffer {
                        id: offer,
                        from: id.clone(),
                        kind: StatecraftOfferKind::Treaty(draft.clone()),
                        expires,
                    });
                    self.set_cooldown(id, target, 180);
                    self.event(id, false, format!("Treaty draft sent to {them}."));
                    self.event(
                        target,
                        true,
                        format!(
                            "{me} sends a treaty draft. It stands until {}.",
                            date(expires)
                        ),
                    );
                } else if refused {
                    self.set_cooldown(id, target, 20);
                    self.event(
                        id,
                        false,
                        format!("{them} will not sign the treaty as drafted."),
                    );
                } else {
                    self.sign_treaty(content, id, target, draft);
                    self.set_cooldown(id, target, 45);
                }
            }
            StatecraftOrder::BreakTreaty { treaty } => self.break_treaty(content, id, *treaty),
            StatecraftOrder::RenewTreaty { treaty } => {
                let Some(t) = self.sc().treaties.iter().find(|t| t.id == *treaty).cloned() else {
                    return;
                };
                let other = t.other(id).clone();
                let them = name(content, &other);
                if refused {
                    self.event(id, false, format!("{them} lets the treaty run out."));
                    return;
                }
                for x in &mut self.sc_mut().treaties {
                    if x.id == *treaty {
                        x.expires = CampaignDay::new(x.expires.units() + 365 * x.years);
                        x.imposed = false;
                    }
                }
                self.shift_trust(id, &other, 6);
                self.shift_trust(&other, id, 6);
                self.event(id, false, format!("Treaty with {them} renewed."));
                self.event(
                    &other,
                    other == player,
                    format!("Treaty with {me} renewed."),
                );
            }
            _ => {}
        }
    }
    /// Put a draft written by `from` into force.
    pub(super) fn sign_treaty(
        &mut self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        draft: &TreatyDraft,
    ) {
        if draft.favour {
            self.spend_favour(from, to);
        }
        self.enact_treaty(
            content,
            from,
            to,
            &draft.give,
            &draft.want,
            draft.years,
            false,
        );
        self.shift_trust(from, to, 4);
        self.shift_trust(to, from, 4);
        self.st_mut().shift_opinion(from, to, 6);
        let (a, b) = (name(content, from), name(content, to));
        let summary = |list: &[TreatyArticle]| {
            if list.is_empty() {
                "nothing".to_string()
            } else {
                and_list(
                    &list
                        .iter()
                        .map(|x| article_text(content, x).to_lowercase_first())
                        .collect::<Vec<_>>(),
                )
            }
        };
        let text = format!(
            "{a} and {b} sign a treaty: {a} gives {}; {b} gives {}.",
            summary(&draft.give),
            summary(&draft.want)
        );
        let player = self.player.clone();
        self.event(from, false, text.clone());
        self.event(to, false, text.clone());
        // Only deals that touch the player's friends, rivals or neighbours are news.
        let watching = from != &player
            && to != &player
            && [from, to].into_iter().any(|x| {
                self.sc().is_rival(&player, x) || self.st().has_pact(&player, x, Pact::Alliance)
            });
        if watching {
            self.event(&player, false, format!("World news: {text}"));
        }
    }
    /// Create the treaty and settle everything that happens on signature.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn enact_treaty(
        &mut self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
        a_gives: &[TreatyArticle],
        b_gives: &[TreatyArticle],
        years: u32,
        imposed: bool,
    ) {
        use TreatyArticle as A;
        for (giver, taker, list) in [(a, b, a_gives), (b, a, b_gives)] {
            for x in list {
                let cash = self.article_cash(content, giver, taker, x);
                if cash > 0 {
                    let paid = self.strategy_spend(
                        giver,
                        Account::External,
                        cash,
                        "Treaty payment sent",
                        false,
                    );
                    if paid > 0 {
                        self.strategy_receive(taker, paid, "Treaty payment received");
                    }
                }
                match x {
                    A::Favour => self.owe_favour(taker, giver),
                    A::DebtRelief => self.nation_mut(giver).gain_prestige(1),
                    A::Extradition
                        if self.is_competitive(content, giver)
                            && !self.is_competitive(content, taker) =>
                    {
                        self.nation_mut(giver).gain_prestige(-3);
                    }
                    A::PoliticalReform => {
                        let c = self.countries.get_mut(giver).expect("country");
                        nudge(&mut c.elite_support, -8, 0, 100);
                        self.nation_mut(taker).gain_prestige(3);
                    }
                    A::SphereRecognition { state } => {
                        if let Some(m) = self.st_mut().minors.get_mut(state) {
                            if let Some(v) = m.influence.get_mut(giver) {
                                *v = (*v - 15).max(1);
                            }
                            m.gain(taker, 10);
                        }
                        self.recall_from(giver, state);
                    }
                    A::NonInterference { state } => self.recall_from(giver, state),
                    _ => {}
                }
            }
        }
        let lasting = |list: &[TreatyArticle]| -> Vec<TreatyArticle> {
            list.iter().filter(|x| !x.immediate()).cloned().collect()
        };
        let (a_gives, b_gives) = (lasting(a_gives), lasting(b_gives));
        // A deal of one-off payments leaves goodwill but no text to administer.
        if !(a_gives.is_empty() && b_gives.is_empty()) {
            let signed = self.day;
            let state = self.st_mut();
            let id = state.allocate();
            state.statecraft.treaties.push(Treaty {
                id,
                a: a.clone(),
                b: b.clone(),
                a_gives,
                b_gives,
                signed,
                expires: CampaignDay::new(signed.units() + 365 * years),
                years,
                imposed,
            });
        }
        self.review_spheres(content);
        self.refresh_statecraft(content);
    }
    pub(super) fn recall_from(&mut self, id: &CountryId, code: &str) {
        self.nation_mut(id).envoys.retain(|e| e.target != code);
    }
    pub(super) fn break_treaty(&mut self, content: &Content, id: &CountryId, treaty: u64) {
        let list = &mut self.sc_mut().treaties;
        let Some(index) = list.iter().position(|t| t.id == treaty) else {
            return;
        };
        let t = list.remove(index);
        let other = t.other(id).clone();
        let (me, them) = (name(content, id), name(content, &other));
        if t.imposed {
            self.shift_trust(&other, id, -15);
            self.incident(id, &other, "Threw off an imposed treaty", -15);
            self.add_infamy(id, 3, &format!("Threw off a treaty imposed by {them}"));
        } else {
            self.shift_trust(&other, id, -35);
            self.shift_world_trust(id, &other, -6);
            self.incident(id, &other, "A broken treaty", -25);
            self.nation_mut(id).gain_prestige(-5);
            self.add_infamy(id, 7, &format!("Broke a treaty with {them}"));
        }
        self.world_news(
            &[id, &other],
            &format!("{me} breaks its treaty with {them}."),
        );
    }
    /// True while a treaty keeps `id` out of a regional state.
    pub fn pledged_out(&self, id: &CountryId, code: &str) -> Option<&Treaty> {
        self.strategy
            .as_ref()?
            .statecraft
            .treaties
            .iter()
            .find(|t| t.binds(id) && t.gives(id).iter().any(|x| x.place() == Some(code)))
    }
    /// Acting in a state one has promised to leave alone breaks that promise.
    pub(super) fn breach_pledges(&mut self, content: &Content, id: &CountryId, code: &str) {
        while let Some(t) = self.pledged_out(id, code).map(|t| t.id) {
            self.break_treaty(content, id, t);
        }
    }
    pub(super) fn expire_treaties(&mut self, content: &Content) {
        let day = self.day;
        let ended: Vec<Treaty> = self
            .sc()
            .treaties
            .iter()
            .filter(|t| t.expires <= day || self.st().at_war(&t.a, &t.b))
            .cloned()
            .collect();
        let player = self.player.clone();
        for t in ended {
            self.sc_mut().treaties.retain(|x| x.id != t.id);
            let kept = t.expires <= day;
            for (x, y) in [(&t.a, &t.b), (&t.b, &t.a)] {
                if kept && !t.imposed {
                    self.shift_trust(x, y, 10);
                }
                let them = name(content, y);
                self.event(
                    x,
                    false,
                    if kept {
                        format!("The treaty with {them} runs out with every promise kept.")
                    } else {
                        format!("War tears up the treaty with {them}.")
                    },
                );
            }
        }
        // One reminder when renewal talks open.
        let soon: Vec<CountryId> = self
            .sc()
            .treaties
            .iter()
            .filter(|t| {
                t.binds(&player) && !t.imposed && t.expires.units() == day.units() + RENEWAL_DAYS
            })
            .map(|t| t.other(&player).clone())
            .collect();
        for other in soon {
            let them = name(content, &other);
            self.event(
                &player,
                false,
                format!("The treaty with {them} ends in six months. Renewal talks are open."),
            );
        }
    }
}
/// Article labels start with a capital; inside a sentence they should not.
pub(super) trait LowerFirst {
    fn to_lowercase_first(&self) -> String;
}
impl LowerFirst for String {
    fn to_lowercase_first(&self) -> String {
        let mut chars = self.chars();
        chars.next().map_or_else(String::new, |c| {
            c.to_lowercase().collect::<String>() + chars.as_str()
        })
    }
}
