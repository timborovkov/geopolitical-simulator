//! What a charter can say, what it does, and how members decide.
use super::*;

simple_enum!(OrgArticle {
    Consultation => "Regular consultation",
    NonInterference => "Non-interference",
    HumanRights => "Democracy and human rights",
    ArmsLimits => "Border trust and arms limits",
    SharedIntelligence => "Shared intelligence",
    DefenceClause => "Mutual defence",
    TradeRules => "Common trade rules",
    FreeTrade => "Free trade area",
    CustomsUnion => "Customs union",
    SingleMarket => "Single market",
    FreeMovement => "Open borders",
    CommonBudget => "Common budget",
    DevelopmentBank => "Development bank",
    ProductionQuotas => "Production quotas",
    Court => "Common court",
    CommonParliament => "Common parliament",
    CommonCurrency => "Common currency",
    FiscalUnion => "Common taxes and debt",
    CommonForeignPolicy => "Common foreign policy",
    CommonDefence => "Common armed forces",
    HealthService => "Common health service",
    ClimateTreaty => "Climate treaty",
});
simple_enum!(
    /// What the members can be asked to decide.
    OrgMatter {
        Admission => "New members", Charter => "Changes to the charter", Budget => "Budget and quotas",
        Sanctions => "Sanctions", Suspension => "Suspension", Chair => "The chair",
    }
);
simple_enum!(OrgRule {
    Unanimity => "Unanimity",
    Qualified => "Qualified majority",
    Majority => "Simple majority",
    Weighted => "Votes by weight",
    Leader => "The chair decides",
});
impl OrgRule {
    pub fn text(self) -> &'static str {
        match self {
            Self::Unanimity => {
                "One vote against is enough to stop it. Abstaining does not, as long as a third are for it."
            }
            Self::Qualified => "Two thirds of the votes, with 60% of the weight behind them.",
            Self::Majority => "More votes for than against. Every member counts the same.",
            Self::Weighted => "Votes count by size of economy.",
            Self::Leader => "The chair decides after hearing the members.",
        }
    }
}
impl OrgArticle {
    pub fn info(self) -> (&'static str, &'static str, &'static str, i32) {
        // Effect, obligation, icon, weight.
        match self {
            Self::Consultation => (
                "Members trust one another more: +1 where relations settle",
                "Send a delegation",
                "users_three",
                1,
            ),
            Self::NonInterference => (
                "+5 to standing firm when another power makes demands",
                "Stay out of one another's politics",
                "lock",
                1,
            ),
            Self::HumanRights => (
                "+0.06 influence a day",
                "Contested elections, or membership is suspended",
                "scales",
                6,
            ),
            Self::ArmsLimits => (
                "Members treat one another as partners",
                "Arms cost 2% more",
                "handshake",
                3,
            ),
            Self::SharedIntelligence => (
                "+5% covert security, and services share what they know",
                "Open your files to the others",
                "eye",
                6,
            ),
            Self::DefenceClause => (
                "+4% combat strength; an attack on one is an attack on all",
                "Fight for every member that is attacked",
                "shield",
                14,
            ),
            Self::TradeRules => (
                "+0.01% of GDP a year",
                "Tariffs of 35% cost 10 influence more",
                "scroll",
                3,
            ),
            Self::FreeTrade => (
                "Goods pass without duty: income by the size of the partners' economies",
                "No duties and no trade sanctions against members",
                "package",
                5,
            ),
            Self::CustomsUnion => (
                "More trade, and one tariff towards the rest of the world",
                "Raising a tariff costs 10 influence more: the partners must agree",
                "boat",
                6,
            ),
            Self::SingleMarket => (
                "The same rules for every company: twice the income of a free trade area",
                "Accept common rules at home",
                "storefront",
                16,
            ),
            Self::FreeMovement => (
                "+0.01% of GDP a year; no passport checks between members",
                "Open borders; some voters mind",
                "airplane",
                4,
            ),
            Self::CommonBudget => (
                "Richer members pay, poorer members receive",
                "Yearly contributions",
                "coins",
                6,
            ),
            Self::DevelopmentBank => (
                "Cheap loans: poorer members gain, smaller ones grow steadier",
                "The richest members put up the capital",
                "bank",
                4,
            ),
            Self::ProductionQuotas => (
                "Members pump less together and oil grows dearer",
                "Keep to your share of the cut",
                "drop",
                4,
            ),
            Self::Court => (
                "Quarrels end before judges: +4 cohesion",
                "Obey its rulings",
                "gavel",
                4,
            ),
            Self::CommonParliament => (
                "Citizens feel heard: +6 cohesion",
                "Share the making of laws",
                "users_three",
                2,
            ),
            Self::CommonCurrency => (
                "One currency: easier trade and lower costs",
                "Give up your own interest rate",
                "coins",
                8,
            ),
            Self::FiscalUnion => (
                "+0.04% of GDP a year; poorer members are carried in bad years",
                "Budgets approved together, debts partly shared",
                "vault",
                12,
            ),
            Self::CommonForeignPolicy => (
                "+0.06 influence a day; sanctions bind everyone",
                "One voice abroad, also when you disagree",
                "globe",
                10,
            ),
            Self::HealthService => (
                "Members warn one another of epidemics and share vaccines",
                "Report outbreaks to the others",
                "medic",
                3,
            ),
            Self::ClimateTreaty => (
                "Every member limits emissions, which slows warming",
                "Carbon policy of at least the first level: 0.04% of GDP a year",
                "globe",
                5,
            ),
            Self::CommonDefence => (
                "+3% combat strength and arms 4% cheaper",
                "Part of your forces under common command",
                "sword",
                14,
            ),
        }
    }
    pub fn effect(self) -> &'static str {
        self.info().0
    }
    pub fn duty(self) -> &'static str {
        self.info().1
    }
    pub fn icon(self) -> &'static str {
        self.info().2
    }
    /// How much of a country's freedom it takes. Drives talks and home politics.
    pub fn weight(self) -> i32 {
        self.info().3
    }
    pub fn close(self) -> bool {
        matches!(
            self,
            Self::ArmsLimits
                | Self::SharedIntelligence
                | Self::DefenceClause
                | Self::CustomsUnion
                | Self::SingleMarket
                | Self::CommonForeignPolicy
        )
    }
    /// What has to be in the charter first.
    pub fn needs(self) -> &'static [OrgArticle] {
        match self {
            Self::CustomsUnion => &[Self::FreeTrade],
            Self::SingleMarket => &[Self::CustomsUnion, Self::Court],
            Self::CommonCurrency => &[Self::SingleMarket],
            Self::FiscalUnion => &[Self::CommonCurrency, Self::CommonBudget],
            Self::CommonForeignPolicy => &[Self::Consultation, Self::CommonParliament],
            Self::CommonDefence => &[Self::CommonForeignPolicy],
            _ => &[],
        }
    }
    /// Changes that need a treaty ratified by every member.
    pub fn deep(self) -> bool {
        self.weight() >= 8
    }
    /// A member may stay out while the others go ahead.
    pub fn may_opt_out(self) -> bool {
        matches!(
            self,
            Self::CommonCurrency
                | Self::FreeMovement
                | Self::FiscalUnion
                | Self::CommonForeignPolicy
                | Self::CommonDefence
        )
    }
    /// Least cohesion before members will talk about it.
    pub fn cohesion(self) -> i32 {
        match self {
            Self::CommonDefence => 72,
            Self::CommonForeignPolicy | Self::FiscalUnion => 66,
            Self::CommonCurrency | Self::SingleMarket => 60,
            _ if self.weight() >= 6 => 52,
            _ => 35,
        }
    }
    /// How odd this looks in a charter written for something else.
    pub fn strange_to(self, field: OrgField) -> bool {
        use OrgField as F;
        match self {
            Self::DefenceClause | Self::ArmsLimits | Self::SharedIntelligence => {
                field == F::Economic
            }
            Self::TradeRules
            | Self::FreeTrade
            | Self::CustomsUnion
            | Self::SingleMarket
            | Self::FreeMovement
            | Self::CommonCurrency => field == F::Security,
            Self::HumanRights => field == F::Economic,
            Self::Court => field == F::Security,
            Self::DevelopmentBank => field != F::Economic,
            Self::HealthService | Self::ClimateTreaty => field == F::Security,
            _ => false,
        }
    }
    /// Offered when a new organisation is founded; the rest takes treaties.
    pub fn at_founding(self) -> bool {
        !matches!(
            self,
            Self::SingleMarket
                | Self::CommonCurrency
                | Self::FiscalUnion
                | Self::CommonForeignPolicy
                | Self::CommonDefence
                | Self::CommonParliament
        )
    }
}
impl OrgScope {
    /// A part of the world, which governments pick when they found something of their own.
    pub(super) fn regional(self) -> bool {
        matches!(
            self,
            Self::Europe
                | Self::InnerAsia
                | Self::SoutheastAsia
                | Self::SouthAsia
                | Self::Pacific
                | Self::Arab
                | Self::Africa
                | Self::SouthernAfrica
                | Self::Americas
                | Self::SouthAmerica
        )
    }
    /// The label inside a sentence.
    pub(super) fn within(self) -> String {
        let label = self.label();
        if [
            "Any ",
            "By ",
            "Former ",
            "Countries ",
            "Leading ",
            "Mostly ",
        ]
        .iter()
        .any(|s| label.starts_with(s))
        {
            orders::lower_first_plain(label)
        } else {
            label.to_owned()
        }
    }
}
