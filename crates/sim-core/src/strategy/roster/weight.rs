//! How much attention the many smaller nations get: fewer decisions, and quarrels only
//! where they have something to quarrel about. Nothing here touches the older powers.
use super::super::views::gdp;
use super::*;

/// Output in millions from which a country's cabinet decides every second month.
const MIDDLING_GDP: i64 = 100_000;

impl World {
    /// The cabinet of a smaller nation takes no initiative this month. War, revolt,
    /// an unanswered rescue offer and a treasury that is running dry always bring it
    /// together.
    pub(crate) fn cabinet_rests(&self, content: &Content, id: &CountryId) -> bool {
        if !is_world_power(&id.0) {
            return false;
        }
        let Some(state) = &self.strategy else {
            return false;
        };
        let every = if gdp(content, id) >= MIDDLING_GDP {
            2
        } else {
            4
        };
        // Neighbours in the list meet in different months.
        let turn = id.0.bytes().map(u32::from).sum::<u32>();
        if (self.day.units() / 30 + turn).is_multiple_of(every) {
            return false;
        }
        let needed = (gdp(content, id) / 100).max(self.yearly_interest(id) / 6);
        let running_dry = self.countries[id].available_cash().0 < needed
            && self.purse(id).missed_since.is_none()
            && !self.in_default(id);
        !running_dry
            && state.wars_of(id).next().is_none()
            && self.polity(id).upheaval.is_none()
            && self.purse(id).offer.is_none()
    }
}
/// Open quarrels as the world feels them: those of smaller nations count a quarter.
pub(in crate::strategy) fn world_quarrels(relations: &[Relation]) -> i32 {
    let (mut large, mut small) = (0, 0);
    for r in relations.iter().filter(|r| r.opinion <= -40) {
        if is_world_power(&r.a.0) || is_world_power(&r.b.0) {
            small += 1;
        } else {
            large += 1;
        }
    }
    large + small / 4
}
/// Two smaller nations far apart have no freighters to seize from each other.
pub(in crate::strategy) fn worth_a_quarrel(
    state: &StrategyState,
    rules: &StrategyDefinition,
    x: &CountryId,
    y: &CountryId,
) -> bool {
    !is_world_power(&x.0) && !is_world_power(&y.0)
        || rules.adjacent(x, y)
        || state.opinion(x, y) <= -20
}
impl StrategyState {
    /// Whether two governments would think of a treaty with each other. Smaller nations
    /// deal with their own part of the world and with friends.
    pub(in crate::strategy) fn on_the_list(&self, a: &CountryId, b: &CountryId) -> bool {
        let home = |c: &CountryId| power_kit(&c.0).map(|k| k.home);
        !is_world_power(&a.0) && !is_world_power(&b.0)
            || self.opinion(a, b) >= 15
            || home(a).is_some() && home(a) == home(b)
    }
}
/// Whether a government would think of courting a state at all: the smaller nations look
/// to their own part of the world.
pub fn within_reach(rules: &StrategyDefinition, id: &CountryId, code: &str) -> bool {
    if !is_world_power(&id.0) {
        return true;
    }
    let region = |c: &str| rules.minor(c).map(|m| m.region.as_str());
    code != id.0 && region(code) == region(&id.0)
}
