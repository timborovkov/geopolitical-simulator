//! What a peace treaty leaves behind: obligations that run for years, are paid month by
//! month, and can be broken, which hands the other side new grounds for war.
use super::super::views::{money_text, name, target_name};
use super::*;

/// Years that every lasting peace term runs.
pub const CLAUSE_YEARS: u32 = 5;
const CLAUSE_DAYS: u32 = CLAUSE_YEARS * 365;
/// Yearly reparations in ten-thousandths of the payer's GDP.
pub const TRIBUTE_BPS: i32 = 80;
/// Missed payments after which the treaty counts as broken.
const MISSED: i32 = 6;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClauseKind {
    Tribute,
    DemilitarisedZone,
    HandsOff { state: String },
    Disarmament,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Clause {
    pub id: u64,
    pub kind: ClauseKind,
    /// Who may insist on it, and who has to keep it.
    pub holder: CountryId,
    pub bound: CountryId,
    pub since: CampaignDay,
    pub until: CampaignDay,
    #[serde(default)]
    pub paid: i64,
    #[serde(default)]
    pub missed: i32,
}

impl World {
    pub fn clause_name(&self, content: &Content, c: &Clause) -> String {
        match &c.kind {
            ClauseKind::Tribute => "Yearly reparations".into(),
            ClauseKind::DemilitarisedZone => "Demilitarised border zone".into(),
            ClauseKind::HandsOff { state } => {
                format!("Hands off {}", target_name(content, state))
            }
            ClauseKind::Disarmament => "Disarmament".into(),
        }
    }
    /// Peace terms still running between two governments, or for one of them.
    pub fn clauses_of<'a>(&'a self, id: &CountryId) -> impl Iterator<Item = &'a Clause> + use<'a> {
        let id = id.clone();
        self.strategy
            .iter()
            .flat_map(|s| &s.theatre.clauses)
            .filter(move |c| c.holder == id || c.bound == id)
    }
    /// A demilitarised zone lies between these two.
    pub fn border_zone(&self, a: &CountryId, b: &CountryId) -> Option<&Clause> {
        self.clauses_of(a)
            .find(|c| c.kind == ClauseKind::DemilitarisedZone && (&c.holder == b || &c.bound == b))
    }
    pub(crate) fn write_clause(&mut self, holder: &CountryId, bound: &CountryId, kind: ClauseKind) {
        let since = self.day;
        let id = self.st_mut().allocate();
        let clauses = &mut self.th_mut().clauses;
        clauses.retain(|c| c.kind != kind || &c.holder != holder || &c.bound != bound);
        clauses.push(Clause {
            id,
            kind,
            holder: holder.clone(),
            bound: bound.clone(),
            since,
            until: CampaignDay::new(since.units() + CLAUSE_DAYS),
            paid: 0,
            missed: 0,
        });
    }
    /// A new war between the two sweeps the old peace away.
    pub(crate) fn tear_up_peace(&mut self, a: &CountryId, b: &CountryId) {
        let theatre = self.th_mut();
        let pair = |x: &CountryId, y: &CountryId| (x == a && y == b) || (x == b && y == a);
        theatre.clauses.retain(|c| !pair(&c.holder, &c.bound));
        theatre.frozen.retain(|f| !pair(&f.a, &f.b));
    }
    /// Payments fall due every thirtieth day.
    pub(super) fn settle_clauses(&mut self, content: &Content) {
        let day = self.day;
        let ended: Vec<Clause> = self
            .th()
            .clauses
            .iter()
            .filter(|c| c.until <= day)
            .cloned()
            .collect();
        self.th_mut().clauses.retain(|c| c.until > day);
        let player = self.player.clone();
        for c in ended
            .iter()
            .filter(|c| c.holder == player || c.bound == player)
        {
            let title = self.clause_name(content, c);
            let them = name(
                content,
                if c.holder == player {
                    &c.bound
                } else {
                    &c.holder
                },
            );
            self.event(
                &player,
                false,
                format!("{title}: the obligation between you and {them} has run out."),
            );
        }
        let due: Vec<Clause> = self
            .th()
            .clauses
            .iter()
            .filter(|c| c.kind == ClauseKind::Tribute)
            .cloned()
            .collect();
        for c in due {
            let sum = (self.bps(content, &c.bound, TRIBUTE_BPS) / 12).max(1);
            let paid = self.strategy_spend(
                &c.bound,
                Account::External,
                sum,
                "Yearly reparations paid",
                false,
            );
            if paid > 0 {
                self.strategy_receive(&c.holder, paid, "Yearly reparations received");
            }
            let short = paid * 2 < sum;
            let mut broken = false;
            if let Some(x) = self.th_mut().clauses.iter_mut().find(|x| x.id == c.id) {
                x.paid += paid;
                x.missed += i32::from(short);
                broken = x.missed >= MISSED;
            }
            if broken {
                self.break_clause(content, c.id, false);
            }
        }
    }
    /// End an obligation before its time. `defiant` when the government chose to.
    pub(super) fn break_clause(&mut self, content: &Content, id: u64, defiant: bool) {
        let clauses = &mut self.th_mut().clauses;
        let Some(index) = clauses.iter().position(|c| c.id == id) else {
            return;
        };
        let c = clauses.remove(index);
        let (us, them) = (name(content, &c.bound), name(content, &c.holder));
        let title = self.clause_name(content, &c);
        if c.kind == ClauseKind::Disarmament {
            self.nation_mut(&c.bound).disarmed_until = None;
        }
        self.add_ground(
            content,
            &c.holder,
            &c.bound,
            GroundKind::BrokenPeace,
            None,
            if defiant { 40 } else { 22 },
        );
        // Whoever breaks the peace cannot hide behind its truce for long.
        let day = self.day;
        let soon = CampaignDay::new(day.units() + 60);
        let r = self.st_mut().relation_mut(&c.holder, &c.bound);
        if r.truce_until.is_some_and(|t| t > soon) {
            r.truce_until = Some(soon);
        }
        self.st_mut()
            .shift_opinion(&c.bound, &c.holder, if defiant { -20 } else { -8 });
        if defiant {
            self.shift_trust(&c.holder, &c.bound, -15);
            self.shift_world_trust(&c.bound, &c.holder, -3);
            self.add_infamy(&c.bound, 4, &format!("Broke the peace with {them}"));
            self.shift_tension(1);
        }
        let text = if defiant {
            format!("{us} tears up part of its peace with {them}. Gone: {title}.")
        } else {
            format!("{us} can no longer pay what it owes {them} under the peace.")
        };
        self.world_news(&[&c.bound, &c.holder], &text);
    }
    /// Moving into a state one has sworn to leave alone.
    pub(crate) fn hands_off_tested(&mut self, content: &Content, actor: &CountryId, code: &str) {
        let broken: Vec<u64> = self
            .th()
            .clauses
            .iter()
            .filter(|c| {
                &c.bound == actor
                    && matches!(&c.kind, ClauseKind::HandsOff { state } if state == code)
            })
            .map(|c| c.id)
            .collect();
        for id in broken {
            self.break_clause(content, id, true);
        }
    }
    pub(super) fn break_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        clause: u64,
        q: &mut Quote,
    ) -> Result<(), String> {
        let c = self
            .th()
            .clauses
            .iter()
            .find(|c| c.id == clause)
            .ok_or("That obligation has run out.")?;
        if &c.bound != actor {
            return Err("The other side has to keep this one, not you.".into());
        }
        let them = name(content, &c.holder);
        q.influence = 10;
        q.lines = vec![
            match &c.kind {
                ClauseKind::Tribute => format!(
                    "Saves {} a year",
                    money_text(self.bps(content, actor, TRIBUTE_BPS))
                ),
                ClauseKind::DemilitarisedZone => "Your troops return to the border".into(),
                ClauseKind::HandsOff { state } => {
                    format!("Your hands are free in {}", target_name(content, state))
                }
                ClauseKind::Disarmament => "Recruiting and offensive war are allowed again".into(),
            },
            format!("{them} gains strong grounds for war"),
            "Any truce between you ends within 60 days".into(),
            "+4 infamy; −20 opinion and −15 trust with them".into(),
        ];
        Ok(())
    }
    /// Now and then a government that has recovered its strength stops paying.
    pub(super) fn ai_clauses(&mut self, content: &Content, id: &CountryId) {
        let Some(c) = self.th().clauses.iter().find(|c| &c.bound == id).cloned() else {
            return;
        };
        let age = self.day.units() - c.since.units();
        let strong = self.nation(id).total_force() * 10 >= self.nation(&c.holder).total_force() * 7;
        if age >= 540
            && strong
            && self.st().opinion(id, &c.holder) <= -40
            && self.ai_chance(id, "tear up", 1 + self.assertiveness(content, id) / 20)
        {
            self.ai_order(
                content,
                id,
                StrategyAction::Theatre(TheatreOrder::BreakClause { clause: c.id }),
            );
        }
    }
    pub(super) fn clauses_valid(&self, content: &Content) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        let rules = content.strategy.as_ref().expect("rules");
        state.theatre.clauses.iter().all(|c| {
            c.id < state.next_id
                && known(&c.holder)
                && known(&c.bound)
                && c.holder != c.bound
                && c.paid >= 0
                && (0..=MISSED).contains(&c.missed)
                && match &c.kind {
                    ClauseKind::HandsOff { state } => rules.minor(state).is_some(),
                    _ => true,
                }
        })
    }
}
