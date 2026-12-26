//! The economy of the player's country: its buildings, its market, what is under construction,
//! and the budget that the treasury shows.
use super::industry::{good_color, good_icon};
use super::lens::{Lens, Shade};
use super::population::page::figure;
use super::*;

mod buildings;
mod goods;
mod maps;
mod parts;
mod purse;
mod sites;
#[cfg(test)]
mod tests;
mod works;
pub(super) use maps::{fills, hint, largest, legend, shade};
use parts::*;
pub(crate) use purse::budget;
pub(crate) use sites::ordered;
pub(super) use sites::{alerts, build_here, standing, weight};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum View {
    #[default]
    Buildings,
    Market,
    Construction,
    Trade,
    Energy,
}
/// What a click inside one page asks another page to open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Jump {
    Kind(usize),
    Good(usize),
}
#[derive(Default)]
pub struct Economy {
    pub(super) view: View,
    pub(super) buildings: buildings::Buildings,
    pub(super) goods: goods::Goods,
}
/// Whether this campaign runs the economy of goods and buildings.
pub(crate) fn runs(world: &World) -> bool {
    state(world).is_some_and(|s| s.economy.books.contains_key(&world.player.0))
}
fn order(order: EcoOrder) -> StrategyAction {
    StrategyAction::Economy(order)
}
impl Economy {
    /// Whether the page of one building or good is open.
    pub(super) fn inside(&self) -> bool {
        match self.view {
            View::Buildings => self.buildings.kind.is_some(),
            View::Market => self.goods.good.is_some(),
            _ => false,
        }
    }
    /// Back to the list.
    pub(super) fn leave(&mut self) {
        match self.view {
            View::Buildings => self.buildings.kind = None,
            View::Market => self.goods.good = None,
            _ => {}
        }
    }
    /// The pages of the industry ministry. `Err` names a page that another module draws.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Result<Option<Outcome>, View> {
        let Some(s) = state(world) else {
            return Ok(None);
        };
        let (e, me) = (&s.economy, world.player.0.as_str());
        if let Some(jump) = sites::asked(ui) {
            self.follow(jump);
        }
        headline(ui, e, me, world.population_of(me).idle());
        ui.add_space(4.0);
        tabs(
            ui,
            &mut self.view,
            &[
                (View::Buildings, "Buildings"),
                (View::Market, "Market"),
                (View::Construction, "Construction"),
                (View::Trade, "Deals and sanctions"),
                (View::Energy, "Energy"),
            ],
        );
        let (outcome, jump) = match self.view {
            View::Buildings => self.buildings.show(ui, content, world, e),
            View::Market => self.goods.show(ui, content, world, e),
            View::Construction => (works::show(ui, content, world, e), None),
            other => return Err(other),
        };
        if let Some(jump) = jump {
            self.follow(jump);
        }
        Ok(outcome)
    }
    fn follow(&mut self, jump: Jump) {
        match jump {
            Jump::Kind(kind) => {
                self.view = View::Buildings;
                self.buildings.open(kind);
            }
            Jump::Good(good) => {
                self.view = View::Market;
                self.goods.open(good);
            }
        }
    }
}
/// Output, work, prices and building at a glance.
fn headline(ui: &mut Ui, e: &EcoState, me: &str, jobless: i32) {
    let (Some(l), Some(book)) = (e.lands.get(me), e.books.get(me)) else {
        return;
    };
    let year_ago = book
        .past
        .len()
        .checked_sub(14)
        .and_then(|i| book.past.get(i));
    let since = |now: i64, then: i64| (now - then) * 1000 / then.max(1);
    ui.columns(4, |cells| {
        let growth = year_ago.map(|p| since(l.flows.real / ECO_MILLION, p.real));
        figure(
            &mut cells[0],
            "chart",
            theme::ECONOMY,
            &dollars(l.flows.gdp * ECO_WEEKS),
            &growth.map_or("output a year".into(), |g| {
                format!("output, {}", permille_change(g))
            }),
        )
        .on_hover_ui(|ui| {
            let f = &l.flows;
            breakdown(
                ui,
                "Output by who buys it",
                (dollars(f.gdp * ECO_WEEKS), PARCHMENT),
                &[
                    ("Homes", f.homes),
                    ("Government", f.public),
                    ("Building and upkeep", f.building),
                    ("Exports", f.exports),
                    ("Imports", -f.imports),
                    ("Inside the customs union", f.near),
                ]
                .into_iter()
                .filter(|r| r.1 != 0)
                .map(|(name, v)| {
                    (
                        name.to_string(),
                        dollars(v * ECO_WEEKS),
                        sign_color(v),
                    )
                })
                .collect::<Vec<_>>(),
            );
            note(
                ui,
                "The change is against a year ago, at the prices of 2000. Rounding and stocks make up small differences.",
            );
        });
        let (mut staff, mut posts) = (0, 0);
        for b in e.places_of(me).flat_map(|p| &p.buildings) {
            if b.info().category != "subsistence" {
                staff += b.staff;
                posts += b.posts();
            }
        }
        let filled = staff * 1000 / posts.max(1);
        figure(
            &mut cells[1],
            "users",
            if jobless > 100 { WARN } else { GOOD },
            &count_text(staff),
            &format!("at work, {}% idle", jobless / 10),
        )
        .on_hover_text(format!(
            "Idle are those who look for work. {}% of the posts are filled and {} are empty. Businesses that earn money raise wages until somebody comes.",
            filled / 10,
            count_text((posts - staff).max(0))
        ));
        figure(
            &mut cells[2],
            "storefront",
            price_color(l.price_level),
            &price_text(l.price_level),
            "cost of living",
        )
        .on_hover_text("What an ordinary family pays for its needs. 100 is the usual price of the goods in 2000.");
        let points = e.good_report(me, ECO_POINTS);
        // Before the first week only the plans are known.
        let building = match l.flows.building {
            0 => l.weekly_budget(false) + l.invest,
            v => v,
        };
        figure(
            &mut cells[3],
            "hammer",
            theme::INFO,
            &dollars(building * ECO_WEEKS),
            "building a year",
        )
        .on_hover_text(format!(
            "Construction sectors sell at {} of the usual price. The state's sites take {} a year; investors have {} in hand.",
            price_text(points.price),
            dollars(l.weekly_budget(false) * ECO_WEEKS),
            dollars(l.pool)
        ));
    });
}
