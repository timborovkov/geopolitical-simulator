//! How much attention the many smaller nations get: fewer decisions, and quarrels only
//! where they have something to quarrel about. Nothing here touches the older powers.
use super::super::views::gdp;
use super::*;

/// Output in millions from which a country's cabinet decides every second month.
const MIDDLING_GDP: i64 = 100_000;

impl World {
    /// The cabinet of a smaller nation takes no initiative this month. War, revolt and
    /// an unanswered rescue offer always bring it together.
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
        state.wars_of(id).next().is_none()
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
