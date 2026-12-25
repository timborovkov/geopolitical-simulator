//! Wars that were already being fought on 1 January 2000. They stand in
//! `data/wars-2000.json` with their sources. Nobody is blamed for them anew: they open
//! without the price of a declaration, and how they end is up to the campaign.
use super::*;
use std::sync::OnceLock;

/// Days from 1 January 1990 to the opening.
const DECADE: u32 = 3652;

/// A war older than the campaign.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OldWar {
    pub war: u64,
    pub attacker: CountryId,
    pub defender: CountryId,
    /// Days it had lasted when the campaign opened.
    pub fought: u32,
}
#[derive(Deserialize)]
struct Row {
    attacker: String,
    defender: String,
    #[serde(default)]
    attackers: Vec<String>,
    #[serde(default)]
    defenders: Vec<String>,
    goal: WarGoal,
    began: String,
    /// Position of the attackers.
    score: i32,
    /// Dead of the attackers' and of the defenders' side.
    losses: [i64; 2],
    exhaustion: BTreeMap<String, i32>,
    fronts: Vec<FrontRow>,
    /// Province and the country whose army holds it.
    held: Vec<(String, String)>,
    text: String,
}
#[derive(Deserialize)]
struct FrontRow {
    sides: [String; 2],
    progress: i32,
    /// Province in dispute, the side that advances there, and thousandths it has.
    ground: Vec<(String, usize, i32)>,
}
fn rows() -> &'static [Row] {
    #[derive(Deserialize)]
    struct Table {
        wars: Vec<Row>,
    }
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let text = include_str!("../../../../../data/wars-2000.json");
        let table: Table = serde_json::from_str(text).expect("the bundled wars are valid");
        table.wars
    })
}
/// Year, month and day of a date of the nineties.
fn parts(date: &str) -> Option<[u32; 3]> {
    let mut p = date.split('-').map(|x| x.parse().ok());
    Some([p.next()??, p.next()??, p.next()??])
}
/// Days from 1 January 1990 to a date of that decade.
fn nineties(year: u32, month: u32, day: u32) -> u32 {
    let days = |year: u32, month: u32| match month {
        2 => 28 + u32::from(year.is_multiple_of(4)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let years: u32 = (1990..year).map(|y| 365 + u32::from(y % 4 == 0)).sum();
    years + (1..month).map(|m| days(year, m)).sum::<u32>() + day - 1
}

impl World {
    /// The belligerents of an old war while it lasts, and afterwards.
    pub fn old_war(&self, attacker: &CountryId, defender: &CountryId) -> Option<&OldWar> {
        (self.strategy.as_ref()?.theatre.old_wars.iter())
            .find(|w| &w.attacker == attacker && &w.defender == defender)
    }
    /// Days a running war has lasted, with those before the campaign.
    pub fn war_days(&self, war: &War) -> u32 {
        let before = (self.old_war(&war.attacker, &war.defender))
            .filter(|w| w.war == war.id)
            .map_or(0, |w| w.fought);
        self.day.units().saturating_sub(war.started.units()) + before
    }
    /// Date before 2000 on which a war began that was under way at the opening.
    pub fn war_before_2000(&self, attacker: &CountryId, defender: &CountryId) -> Option<String> {
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let from = DECADE.checked_sub(self.old_war(attacker, defender)?.fought)?;
        let (year, month) = (1990..2000)
            .flat_map(|y| (1..=12).map(move |m| (y, m)))
            .rfind(|(y, m)| nineties(*y, *m, 1) <= from)?;
        let day = from - nineties(year, month, 1) + 1;
        Some(format!("{day} {} {year}", MONTHS[month as usize - 1]))
    }
    /// Put the wars of 2000 on the map. Only where all the leading countries play.
    pub(crate) fn open_old_wars(&mut self, content: &Content) {
        if self.strategy.is_none() || self.day.units() != 0 {
            return;
        }
        for row in rows() {
            let id = |c: &String| CountryId(c.clone());
            let (attacker, defender) = (id(&row.attacker), id(&row.defender));
            let plays = |c: &CountryId| self.st().nations.contains_key(c);
            if !plays(&attacker) || !plays(&defender) {
                continue;
            }
            let side = |leader: &CountryId, others: &[String]| -> Vec<CountryId> {
                std::iter::once(leader.clone())
                    .chain(others.iter().map(id).filter(|c| plays(c)))
                    .collect()
            };
            let attackers = side(&attacker, &row.attackers);
            let defenders = side(&defender, &row.defenders);
            let [y, m, d] = parts(&row.began).expect("a date of the nineties");
            let fought = DECADE - nineties(y, m, d);
            let war = self.st_mut().allocate();
            for a in &attackers {
                for b in &defenders {
                    self.sever(a, b);
                    for (x, y) in [(a, b), (b, a)] {
                        if let Some(face) = self.st_mut().minors.get_mut(&x.0) {
                            face.influence.remove(y);
                            face.sphere = face.sphere.take().filter(|s| s != y);
                        }
                    }
                }
            }
            let day = self.day;
            self.st_mut().wars.push(War {
                id: war,
                attacker: attacker.clone(),
                defender: defender.clone(),
                attackers: attackers.clone(),
                defenders: defenders.clone(),
                goal: row.goal,
                started: day,
                score: row.score,
                battles: vec![],
                attacker_losses: row.losses[0],
                defender_losses: row.losses[1],
                offensives: vec![],
            });
            let theatre = self.th_mut();
            theatre.old_wars.push(OldWar {
                war,
                attacker,
                defender,
                fought,
            });
            for (province, by) in &row.held {
                theatre.ground.insert(
                    province.clone(),
                    HeldGround {
                        by: id(by),
                        war,
                        since: day,
                        resistance: 40,
                    },
                );
            }
            for (code, tired) in &row.exhaustion {
                if let Some(n) = self.st_mut().nations.get_mut(&id(code)) {
                    n.exhaustion = *tired;
                }
            }
            self.open_fronts(content, war);
            let theatre = self.th_mut();
            for f in &row.fronts {
                let sides = [id(&f.sides[0]), id(&f.sides[1])];
                let Some(front) = (theatre.fronts.iter_mut())
                    .find(|x| x.war == war && x.kind == FrontKind::Land && x.sides == sides)
                else {
                    continue;
                };
                front.progress = f.progress;
                let axis = theatre.axes.entry(front.id).or_default();
                axis.covered = f.progress;
                for (province, side, taken) in &f.ground {
                    axis.target[*side] = Some(province.clone());
                    axis.ground[*side] = *taken;
                }
            }
            for c in attackers.iter().chain(&defenders) {
                self.ground_accounts(content, c);
                let own = c == &self.player;
                self.event(c, own, row.text.clone());
            }
        }
    }
}
impl StrategyState {
    /// Wars that broke out in the campaign. The older ones are part of the world of 2000,
    /// and its tension and its markets already know them.
    pub(in crate::strategy) fn new_wars(&self) -> usize {
        let old = |w: &&War| self.theatre.old_wars.iter().any(|o| o.war == w.id);
        self.wars.len() - self.wars.iter().filter(old).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_of_the_nineties_count_to_the_opening() {
        assert_eq!(nineties(2000, 1, 1), DECADE);
        assert_eq!(DECADE - nineties(1998, 5, 6), 605);
        assert_eq!(DECADE - nineties(1999, 12, 31), 1);
    }
}
