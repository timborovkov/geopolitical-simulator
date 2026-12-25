//! Struggles for the government that were being fought on 1 January 2000. They stand in
//! `data/civil-wars-2000.json` with their sources; every ending is open.
use super::*;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct RisingRow {
    country: String,
    home: String,
    stage: RebelStage,
    since: String,
    strength: i32,
    #[serde(default)]
    roots: i32,
    /// Lasting anger in the provinces where the rebels are at home.
    anger: i32,
    held: BTreeMap<String, i32>,
    stance: RebelStance,
    /// Days for which an amnesty still runs.
    #[serde(default)]
    amnesty: Option<u32>,
    /// Governments known to help the rebels, and the government.
    #[serde(default)]
    rebels: Vec<String>,
    #[serde(default)]
    government: Vec<String>,
    text: String,
}
fn rising_rows() -> &'static [RisingRow] {
    #[derive(Deserialize)]
    struct Table {
        risings: Vec<RisingRow>,
    }
    static ROWS: OnceLock<Vec<RisingRow>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let text = include_str!("../../../../../data/civil-wars-2000.json");
        let table: Table = serde_json::from_str(text).expect("the bundled civil wars are valid");
        table.risings
    })
}
impl World {
    /// Month and year before 2000 in which an uprising of the opening began.
    pub fn rising_before_2000(&self, id: u64) -> Option<&str> {
        let old = &self.strategy.as_ref()?.rebels.before;
        old.get(&id).map(|o| o.since.as_str())
    }
    /// Who fights the government since when and what they hold, in two sentences.
    pub fn rising_briefing(&self, content: &Content, r: &RebelRising) -> String {
        let since = self
            .rising_before_2000(r.id)
            .map_or_else(|| spelled(r.began), str::to_string);
        let held: Vec<String> = (r.held.iter())
            .filter(|(_, share)| **share > 0)
            .map(|(p, _)| self.province_name(content, p))
            .collect();
        format!(
            "Rebels have fought the government since {since}. {}",
            if held.is_empty() {
                "They hold no land of their own.".to_string()
            } else {
                format!("They hold land in {}.", held.join(" and "))
            }
        )
    }
    pub(crate) fn open_old_risings(&mut self) {
        if self.strategy.is_none() || self.day.units() != 0 {
            return;
        }
        for row in rising_rows() {
            let country = CountryId(row.country.clone());
            if !self.st().nations.contains_key(&country) || !is_world_power(&row.country) {
                continue;
            }
            let day = self.day;
            let id = self.open_rising(
                row.country.clone(),
                row.home.clone(),
                RebelCause::Power,
                row.stage,
            );
            let backers = [
                (&row.rebels, RebelSide::Rebels),
                (&row.government, RebelSide::Government),
            ]
            .into_iter()
            .flat_map(|(all, side)| all.iter().map(move |c| (CountryId(c.clone()), side)))
            .filter(|(c, _)| self.st().nations.contains_key(c))
            .map(|(c, side)| {
                let backing = RebelBacking {
                    side,
                    since: day,
                    known: true,
                };
                (c, backing)
            })
            .collect();
            let r = self.rising_mut(id).expect("uprising");
            r.strength = row.strength;
            r.held.clone_from(&row.held);
            r.stance = row.stance;
            r.amnesty = row.amnesty.map(CampaignDay::new);
            r.backers = backers;
            let s = self.rb_mut();
            s.before.insert(
                id,
                OldRising {
                    since: row.since.clone(),
                    roots: row.roots,
                },
            );
            for p in std::iter::once(&row.home).chain(row.held.keys()) {
                s.anger.insert(p.clone(), row.anger);
            }
            self.rebel_accounts(&country);
            let own = country == self.player;
            self.event(&country, own, row.text.clone());
        }
    }
}
