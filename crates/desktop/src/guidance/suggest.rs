//! Good first choices, worked out from the same quotes and forecasts the panels show.
use super::*;
use sim_core::{FocusOrder, FocusStatus, NationalFocus, Pact, TECHS, Tech};

fn quoted(content: &Content, world: &World, action: &StrategyAction) -> bool {
    world.strategy_quote(content, &world.player, action).is_ok()
}
/// A focus that can start today: at the root of the plan, quick, and closing no other road.
pub fn focus(content: &Content, world: &World) -> Option<&'static NationalFocus> {
    let me = &world.player;
    let plan = sim_core::focus_plan(me)?;
    plan.focuses
        .iter()
        .filter(|f| !f.is_mission() && plan.rivals(f.id).is_empty())
        .filter(|f| {
            world.focus_status(content, me, f.id) == FocusStatus::Open
                && quoted(content, world, &begin(f.id))
        })
        .min_by_key(|f| (plan.depth(f.id), f.days, f.id))
}
/// The order that starts a focus.
pub fn begin(focus: &str) -> StrategyAction {
    StrategyAction::Focus(FocusOrder::Start {
        focus: focus.to_owned(),
    })
}
/// The law most likely to pass, with its chance to become law.
pub fn law(content: &Content, world: &World) -> Option<(Statute, i32)> {
    let me = &world.player;
    let polity = world.politics_of(me)?;
    if polity.bill.is_some() {
        return None;
    }
    Statute::ALL
        .iter()
        .copied()
        // Nobody should stumble into rewriting the constitution.
        .filter(|law| law.regime().is_none())
        .filter(|law| {
            quoted(
                content,
                world,
                &StrategyAction::Politics(PoliticsOrder::Propose {
                    law: *law,
                    decree: false,
                }),
            )
        })
        .map(|law| (law, world.law_odds(me, law).advance))
        .max_by_key(|(law, odds)| (*odds, std::cmp::Reverse(*law as usize)))
        // Quote the figure the law page shows: the whole way to the statute book.
        .map(|(law, _)| (law, world.law_outlook(me, law).chance))
}
/// The smaller state one more envoy wins soonest for its weight, in months.
pub fn posting(content: &Content, world: &World) -> Option<(String, u32)> {
    let (state, rules) = (world.strategy.as_ref()?, content.strategy.as_ref()?);
    let me = &world.player;
    let nation = state.nations.get(me)?;
    rules
        .minors
        .iter()
        .filter(|m| m.code != me.0 && sim_core::within_reach(rules, me, &m.code))
        // A hostile capital is not where a new government sends its first envoy.
        .filter(|m| state.opinion(me, &CountryId(m.code.clone())) > -20)
        .filter(|m| {
            state
                .minors
                .get(&m.code)
                .is_some_and(|s| s.sphere.as_ref() != Some(me))
                && nation.envoys.iter().all(|e| e.target != m.code)
        })
        .filter_map(|m| {
            let months = world.months_to_sphere(content, me, &m.code)?;
            let wait = months as i32;
            Some((m, months, m.weight * 1000 / (4 + wait + wait * wait / 12)))
        })
        .max_by(|a, b| a.2.cmp(&b.2).then_with(|| b.0.code.cmp(&a.0.code)))
        .map(|(m, months, _)| (m.code.clone(), months))
}
/// A power that would say yes to this pact today, the richest trade first, and
/// what trade with it is worth in a year.
pub fn partner(content: &Content, world: &World, pact: Pact) -> Option<(CountryId, i64)> {
    let me = &world.player;
    let state = world.strategy.as_ref()?;
    state
        .nations
        .keys()
        .filter(|other| *other != me && !state.has_pact(me, other, pact))
        .filter(|other| {
            world
                .strategy_quote(
                    content,
                    me,
                    &StrategyAction::ProposePact {
                        target: (*other).clone(),
                        pact,
                    },
                )
                .is_ok_and(|q| q.acceptance.is_none_or(|a| a.accepted()))
        })
        .map(|other| (other.clone(), world.trade_value(content, me, other)))
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
}
/// What to build next, its cost in millions and what it brings, in words.
pub fn works(content: &Content, world: &World) -> Option<(String, i64, String)> {
    let e = &world.strategy.as_ref()?.economy;
    let site = e.best_sites(&world.player.0, None).into_iter().next()?;
    let cost = (site.forecast.cost / sim_core::ECO_MILLION).max(1);
    let text = format!(
        "One level in {} costs {} and would earn {} a year, with work for {} people.",
        world.province_name(content, &site.place),
        sim_core::eco_money(site.forecast.cost),
        sim_core::eco_money(site.forecast.profit * sim_core::ECO_WEEKS),
        sim_core::count_text(site.forecast.posts)
    );
    let name = sim_core::eco_table().kinds[site.kind].name.clone();
    (cost <= world.player_country().available_cash().0).then_some((name, cost, text))
}
/// The cheapest open project.
pub fn study(content: &Content, world: &World) -> Option<&'static Tech> {
    let me = &world.player;
    TECHS
        .iter()
        .filter(|t| {
            t.excludes.is_none()
                && world
                    .strategy_terms(
                        content,
                        me,
                        &StrategyAction::Industry(IndustryOrder::Research { tech: t.key.into() }),
                    )
                    .is_ok()
        })
        .min_by_key(|t| (world.research_cost(me, t).0, t.key))
}
/// Whether the player ever gave an order of this kind in this campaign.
pub fn ever(world: &World, task: Task) -> bool {
    last(world, task).is_some()
}
/// Day of the player's latest order of this kind.
pub fn last(world: &World, task: Task) -> Option<u32> {
    world
        .journal
        .iter()
        .rev()
        .filter(|entry| !entry.ai && entry.command.issuer == world.player)
        .find_map(|entry| match &entry.command.action {
            Action::Strategy { action } if Task::of(action) == Some(task) => {
                Some(entry.command.day.units())
            }
            _ => None,
        })
}

/// The next vote that can turn the government out; regional ones cannot.
pub fn next_vote(polity: &sim_core::Polity) -> Option<sim_core::CampaignDay> {
    polity
        .elections
        .calendar
        .iter()
        .filter(|vote| vote.office != sim_core::ElectedOffice::Regional)
        .map(|vote| vote.day)
        .min()
}
