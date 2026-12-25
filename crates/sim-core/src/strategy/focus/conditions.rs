//! What a focus may ask of the world, and how that reads.
use super::*;
use crate::strategy::views::gdp;

/// A fact about the country or the world that opens, holds or ends something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusCondition {
    Elected,
    Unelected,
    Rule(&'static [Regime]),
    Law(Statute),
    /// The governing party stands left or right on the economy.
    Left,
    Right,
    /// The governing party stands open or traditional on society.
    Liberal,
    Traditional,
    /// A group sits in government.
    Governs(GroupKind),
    Peace,
    War,
    Ally(&'static str),
    Allies(i64),
    TradePartner(&'static str),
    TradePartners(i64),
    /// Opinion of another power at or above a level.
    Friend(&'static str, i64),
    /// Opinion of another power at or below a level.
    Cold(&'static str, i64),
    /// Full embassies on both sides.
    Embassy(&'static str),
    Org(OrgField),
    ChairsOrg,
    /// Smaller states in the sphere.
    Sphere(i64),
    Region(&'static str, i64),
    State(&'static str),
    Foothold(&'static str, i64),
    Tech(&'static str),
    Built(&'static str),
    Industry(Good, i64),
    /// Sells more of a good abroad than it buys.
    Exports(Good),
    Approval(i64),
    Legitimacy(i64),
    UnrestBelow(i64),
    UnrestAbove(i64),
    Prestige(i64),
    /// Debt below a share of GDP, in percent.
    DebtBelow(i64),
    DebtAbove(i64),
    /// Power supply below a level.
    EnergyBelow(i64),
    /// Place among the powers, 1 being the strongest.
    Rank(i64),
    Year(u32),
    Quiet(FlashpointId, i64),
    Hot(FlashpointId, i64),
    /// One of these smaller states has stability below a level.
    Troubled(&'static [&'static str], i64),
    /// A crash of share or house prices has happened, or the central bank warns of one.
    PriceCrash,
    TensionBelow(i64),
    TensionAbove(i64),
    InfamyBelow(i64),
    Forces(i64),
    Schooled(i64),
    Service(ServiceBranch, i64),
    /// Nobody holds sanctions against the country.
    NoSanctions,
    Sanctioned,
    Finished(i64),
    Any(&'static [FocusCondition]),
}
/// A condition as it stands today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusCheck {
    pub text: String,
    pub met: bool,
    /// Where things stand and where they should be, when that can be counted.
    pub progress: Option<(i64, i64)>,
}
impl FocusCondition {
    /// Whether a system of rule leaves this path in existence, whatever else changes.
    pub(super) fn fits_rule(&self, regime: &Regime) -> bool {
        match self {
            Self::Elected => regime.competitive(),
            Self::Unelected => !regime.competitive(),
            Self::Rule(list) => list.contains(regime),
            _ => true,
        }
    }
}
/// The system of rule in the middle of a sentence.
fn rule_text(regime: &Regime) -> &'static str {
    match regime {
        Regime::Parliamentary => "a parliament",
        Regime::Presidential => "an elected president",
        Regime::SemiPresidential => "a president and a parliament",
        Regime::SingleParty => "a single party",
        Regime::AbsoluteMonarchy => "a ruling monarch",
        Regime::Theocracy => "the clergy",
        Regime::Personalist => "one leader",
        Regime::Military => "the army",
    }
}
impl World {
    pub fn focus_check(
        &self,
        content: &Content,
        id: &CountryId,
        condition: &FocusCondition,
    ) -> FocusCheck {
        use FocusCondition as C;
        let state = self.st();
        let politics = &state.politics.countries[id];
        let nation = self.nation(id);
        let power = |code: &str| CountryId(code.into());
        let who = |code: &str| target_name(content, code);
        let yes = |met: bool, text: String| FocusCheck {
            text,
            met,
            progress: None,
        };
        let least = |now: i64, goal: i64, text: String| FocusCheck {
            text,
            met: now >= goal,
            progress: Some((now, goal)),
        };
        let most = |now: i64, goal: i64, text: String| FocusCheck {
            text,
            met: now < goal,
            progress: Some((now, goal)),
        };
        let leaning = |f: fn(&Party) -> bool| self.own_party(id).is_some_and(f);
        match condition {
            C::Elected => yes(
                politics.regime.competitive(),
                "Government chosen in elections".into(),
            ),
            C::Unelected => yes(
                !politics.regime.competitive(),
                "Rule without open elections".into(),
            ),
            C::Rule(list) => yes(
                list.contains(&politics.regime),
                format!(
                    "Rule by {}",
                    list.iter().map(rule_text).collect::<Vec<_>>().join(" or ")
                ),
            ),
            C::Law(law) => yes(
                politics.law(law.category()) == *law,
                format!("Law in force: {}", law.label()),
            ),
            C::Left => yes(
                leaning(|p| p.economy < 0),
                "The left is in government".into(),
            ),
            C::Right => yes(
                leaning(|p| p.economy >= 0),
                "The right is in government".into(),
            ),
            C::Liberal => yes(
                leaning(|p| p.society < 0),
                "Social liberals are in government".into(),
            ),
            C::Traditional => yes(
                leaning(|p| p.society >= 0),
                "Traditionalists are in government".into(),
            ),
            C::Governs(kind) => yes(
                politics.governs(*kind),
                format!("In government: {}", self.group_name(id, *kind)),
            ),
            C::Peace => yes(state.wars_of(id).next().is_none(), "At peace".into()),
            C::War => yes(state.wars_of(id).next().is_some(), "At war".into()),
            C::Ally(code) => yes(
                state.has_pact(id, &power(code), Pact::Alliance),
                format!("Alliance with {}", who(code)),
            ),
            C::Allies(n) => least(
                state.partners(id, Pact::Alliance).len() as i64,
                *n,
                "Alliances".into(),
            ),
            C::TradePartner(code) => yes(
                state.has_pact(id, &power(code), Pact::Trade),
                format!("Trade agreement with {}", who(code)),
            ),
            C::TradePartners(n) => least(
                state.partners(id, Pact::Trade).len() as i64,
                *n,
                "Trade agreements".into(),
            ),
            C::Friend(code, v) => least(
                state.opinion(id, &power(code)).into(),
                *v,
                format!("Opinion with {}", who(code)),
            ),
            C::Cold(code, v) => {
                let now = i64::from(state.opinion(id, &power(code)));
                FocusCheck {
                    text: format!("Opinion with {} no better than", who(code)),
                    met: now <= *v,
                    progress: Some((now, *v)),
                }
            }
            C::Embassy(code) => yes(
                self.ties(id, &power(code)) >= Ties::Embassy,
                format!("Full embassies with {}", who(code)),
            ),
            C::Org(field) => yes(
                (state.statecraft.orgs.of(&id.0))
                    .any(|o| o.field == *field && o.close() && o.active(&id.0)),
                match field {
                    OrgField::Security => "Member of a defence pact".into(),
                    OrgField::Economic => "Member of a customs union".into(),
                    OrgField::Political => "Member of a political union".into(),
                },
            ),
            C::ChairsOrg => yes(
                state
                    .statecraft
                    .orgs
                    .of(&id.0)
                    .any(|o| o.chair.as_ref() == Some(&id.0)),
                "Holds the chair of an organisation".into(),
            ),
            C::Sphere(n) => least(
                state.sphere_members(id).count() as i64,
                *n,
                "Smaller states in your sphere".into(),
            ),
            C::Region(region, n) => {
                let rules = content.strategy.as_ref().expect("strategy rules");
                let held = state
                    .sphere_members(id)
                    .filter(|code| rules.minor(code).is_some_and(|m| m.region == *region))
                    .count();
                let place = rules.regions.get(*region).map_or(*region, String::as_str);
                least(held as i64, *n, format!("States in your sphere: {place}"))
            }
            C::State(code) if self.is_power(code) => yes(
                (state.nations[&CountryId((*code).into())].overlord).as_ref() == Some(id),
                format!("{} is your client", who(code)),
            ),
            C::Foothold(code, v) if self.is_power(code) => {
                self.focus_check(content, id, &C::Friend(code, *v))
            }
            C::State(code) => yes(
                state
                    .minors
                    .get(*code)
                    .is_some_and(|m| m.sphere.as_ref() == Some(id)),
                format!("{} in your sphere", who(code)),
            ),
            C::Foothold(code, v) => least(
                state
                    .minors
                    .get(*code)
                    .and_then(|m| m.influence.get(id))
                    .map_or(0, |v| i64::from(*v)),
                *v,
                format!("Influence in {}", who(code)),
            ),
            C::Tech(key) => yes(
                self.has_tech(id, key),
                format!("Technology: {}", tech(key).map_or(*key, |t| t.name)),
            ),
            C::Built(key) => yes(
                self.national_industry(id)
                    .is_some_and(|n| n.research.built.contains_key(*key)),
                format!("Great project: {}", project(key).map_or(*key, |p| p.name)),
            ),
            C::Industry(good, n) => least(
                self.national_industry(id)
                    .map_or(0, |i| i64::from(i.levels[good.index()])),
                *n,
                format!("Level of {}", good.info().industry.to_lowercase()),
            ),
            C::Exports(good) => yes(
                self.national_industry(id).is_some_and(|n| {
                    n.exported[good.index()] > 0
                        && n.exported[good.index()] > n.imported[good.index()]
                }),
                format!("Sells more {} abroad than it buys", good.lower()),
            ),
            C::Approval(n) => least(
                self.countries[id].approval.into(),
                *n,
                "Public approval".into(),
            ),
            C::Legitimacy(n) => least(politics.legitimacy.into(), *n, "Legitimacy".into()),
            C::UnrestBelow(n) => most(politics.unrest.into(), *n, "Unrest below".into()),
            C::UnrestAbove(n) => least(politics.unrest.into(), *n, "Unrest".into()),
            C::Prestige(n) => least(nation.prestige.into(), *n, "Prestige".into()),
            C::DebtBelow(n) => most(
                self.countries[id].debt.0 * 100 / gdp(content, id).max(1),
                *n,
                "Public debt, % of GDP, below".into(),
            ),
            C::DebtAbove(n) => least(
                self.countries[id].debt.0 * 100 / gdp(content, id).max(1),
                *n,
                "Public debt, % of GDP".into(),
            ),
            C::EnergyBelow(n) => most(
                self.countries[id].energy_capacity.into(),
                *n,
                "Power supply, below".into(),
            ),
            C::Rank(n) => {
                let rank = 1 + self
                    .power_ranking(content)
                    .iter()
                    .position(|s| &s.country == id)
                    .unwrap_or(0) as i64;
                FocusCheck {
                    text: "Place among the powers, at worst".into(),
                    met: rank <= *n,
                    progress: Some((rank, *n)),
                }
            }
            C::Year(y) => {
                let now: i64 = date(self.day)[..4].parse().unwrap_or(2000);
                yes(now >= i64::from(*y), format!("The year {y} or later"))
            }
            C::Quiet(place, n) => {
                let f = state.statecraft.flashpoint(*place);
                let settled = f.is_some_and(Flashpoint::is_settled);
                let mut c = most(
                    f.map_or(0, |f| f.heat.into()),
                    *n,
                    format!("Heat in the dispute, below: {}", place.info().name),
                );
                c.met |= settled;
                c
            }
            C::Hot(place, n) => least(
                state
                    .statecraft
                    .flashpoint(*place)
                    .map_or(0, |f| f.heat.into()),
                *n,
                format!("Heat in the dispute: {}", place.info().name),
            ),
            C::PriceCrash => yes(
                self.bubble_felt(id),
                "A crash of share or house prices, or a warning of one".into(),
            ),
            C::Troubled(codes, n) => {
                let now = |code: &&str| state.minors.get(*code).map(|m| i64::from(m.stability));
                let names: Vec<_> = codes.iter().map(|code| who(code)).collect();
                most(
                    codes.iter().filter_map(now).min().unwrap_or(100),
                    *n,
                    format!("Lowest stability of {}, below", names.join(", ")),
                )
            }
            C::TensionBelow(n) => most(state.tension.into(), *n, "World tension below".into()),
            C::TensionAbove(n) => least(state.tension.into(), *n, "World tension".into()),
            C::InfamyBelow(n) => most(self.infamy(id).into(), *n, "Infamy below".into()),
            C::Forces(n) => least(
                nation.total_force().into(),
                *n,
                "Strength of the armed forces".into(),
            ),
            C::Schooled(n) => least(
                state.theatre.command(id).map_or(0, |c| c.steps.into()),
                *n,
                "Steps in one military doctrine".into(),
            ),
            C::Service(branch, n) => least(
                self.branch_level(id, *branch).into(),
                *n,
                format!("Secret service: {}", branch.label().to_lowercase()),
            ),
            C::NoSanctions => yes(
                state.trade.against(id).next().is_none(),
                "No sanctions against you".into(),
            ),
            C::Sanctioned => yes(
                state.trade.against(id).next().is_some(),
                "Sanctions against you".into(),
            ),
            C::Finished(n) => least(nation.completed.len() as i64, *n, "Finished focuses".into()),
            C::Any(list) => {
                let checks: Vec<_> = list
                    .iter()
                    .map(|c| self.focus_check(content, id, c))
                    .collect();
                yes(
                    checks.iter().any(|c| c.met),
                    checks
                        .iter()
                        .map(FocusCheck::line)
                        .collect::<Vec<_>>()
                        .join(", or "),
                )
            }
        }
    }
}
impl FocusCheck {
    /// "Public approval 60 (now 54)".
    pub fn line(&self) -> String {
        match self.progress {
            Some((now, goal)) => format!("{} {goal} (now {now})", self.text),
            None => self.text.clone(),
        }
    }
}
