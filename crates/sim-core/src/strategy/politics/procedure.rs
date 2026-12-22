//! The road from a draft to a law: committees, counted votes in real houses, the
//! upper house, the president, and the closed bodies that decide elsewhere.
//!
//! House names and sizes come from `chambers`; bench behaviour, whips, deals and
//! veto thresholds are simplified for play and are not any country's rules.
use super::chambers::apportion;
use super::engine::law_key;
use super::views::{lower, total};
use super::*;

political_enum!(StageKind {
    Drafting => "Drafting", Committee => "Committee", House => "Vote", Council => "Council",
    Ratification => "Referendum", Assent => "Signature",
});
/// One stop on a bill's way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    pub kind: StageKind,
    pub name: String,
    /// Days before the next decision here.
    pub days: u32,
    /// Which chamber votes, for `StageKind::House`.
    pub house: usize,
}
/// Who sits together and votes together.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum BenchRef {
    Party(PartyId),
    Group(GroupKind),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchCount {
    pub bench: BenchRef,
    pub seats: i32,
    pub yes: i32,
    pub no: i32,
    pub undecided: i32,
    /// Votes with the government of the day.
    pub governs: bool,
    /// From −100, firmly against, to 100.
    pub stance: i32,
    pub reasons: Reasons,
}
/// A head count before a vote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadCount {
    pub name: String,
    pub seats: i32,
    pub need: i32,
    pub yes: i32,
    pub no: i32,
    pub undecided: i32,
    pub benches: Vec<BenchCount>,
    /// Percent chance of reaching `need` today.
    pub chance: i32,
}
/// A recorded vote.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Division {
    pub day: CampaignDay,
    pub law: Statute,
    pub body: String,
    pub yes: i32,
    pub no: i32,
    pub need: i32,
    pub passed: bool,
}
pub const DIVISIONS: usize = 8;
/// Weeks of parliamentary or council time a government can have in hand.
pub const MAX_FLOOR_TIME: i32 = 4;
pub const EXECUTIVE_REST_DAYS: u32 = 540;

/// A bill the government did not write.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SideBill {
    pub law: Statute,
    pub sponsor: GroupKind,
    pub started: CampaignDay,
    /// Day of the vote or, once passed, the last day for a signature.
    pub next: CampaignDay,
    pub passed: bool,
    /// Share of the vote it won, in percent.
    pub share: i32,
}
political_enum!(SideAnswer {
    GiveTime => "Adopt it", Block => "Deny it time", Veto => "Veto it",
});
/// The whole road ahead of a law that is not yet proposed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outlook {
    /// Percent chance that it becomes law at all, without further help.
    pub chance: i32,
    pub days: u32,
    pub stages: Vec<(Stage, i32)>,
}
impl Polity {
    /// The house and party in opposition to the president under a divided executive.
    pub fn cohabitation(&self) -> Option<&PartyId> {
        self.president
            .as_ref()
            .filter(|_| self.regime == Regime::SemiPresidential)
    }
    /// Whether the government answers to a chamber that can bring it down.
    pub fn parliamentary(&self) -> bool {
        matches!(
            self.regime,
            Regime::Parliamentary | Regime::SemiPresidential
        )
    }
    /// Whether a president can sign an order without the legislature.
    pub fn executive_orders(&self) -> bool {
        matches!(self.regime, Regime::Presidential | Regime::SemiPresidential)
    }
}
/// Fields that change the rules of the game and need more than a simple majority.
pub fn constitutional(law: Statute) -> bool {
    matches!(
        law.category(),
        LawCategory::Rule | LawCategory::Ballot | LawCategory::Courts | LawCategory::Regions
    )
}
impl Bill {
    pub(super) fn new(law: Statute, day: CampaignDay, next_review: CampaignDay) -> Self {
        Self {
            law,
            decree: false,
            started: day,
            phase: 0,
            next_review,
            stalls: 0,
            momentum: 0,
            pushed: false,
            compromise: false,
            conceded: false,
            referendum: None,
            reviews: vec![],
            clauses: vec![],
            deals: vec![],
            urgent: false,
            confidence: false,
            delaying: 0,
            returned: false,
        }
    }
}
impl World {
    /// Every stop between the first draft and the statute book.
    pub fn law_route(&self, id: &CountryId, law: Statute, decree: bool) -> Vec<Stage> {
        let p = self.polity(id);
        let stage = |kind, name: &str, days| Stage {
            kind,
            name: name.into(),
            days,
            house: 0,
        };
        if decree {
            return vec![stage(StageKind::Assent, "Decree", 12)];
        }
        let house = |i: usize, days| Stage {
            kind: StageKind::House,
            name: p.chambers[i].name.clone(),
            days,
            house: i,
        };
        let days = self.review_days(id);
        let mut route = vec![stage(StageKind::Drafting, "Drafting", days)];
        let houses = 0..p.chambers.len();
        match p.regime {
            Regime::Parliamentary | Regime::Presidential | Regime::SemiPresidential => {
                route.push(stage(StageKind::Committee, "Committee", days));
                route.extend(houses.map(|i| house(i, days)));
                if p.chambers.is_empty() {
                    route.push(stage(StageKind::Council, "Provisional council", days));
                }
                if law.category() == LawCategory::Rule {
                    route.push(stage(StageKind::Ratification, "National referendum", 45));
                }
                route.push(if p.regime == Regime::Parliamentary {
                    stage(StageKind::Assent, "Formal assent", 7)
                } else {
                    stage(StageKind::Assent, "President's desk", 10)
                });
            }
            Regime::SingleParty => {
                route.push(stage(StageKind::Committee, "Cadre review", days));
                route.push(stage(StageKind::Council, "Politburo", days));
                route.extend(houses.take(1).map(|i| house(i, 8)));
            }
            Regime::AbsoluteMonarchy => {
                route.extend(houses.take(1).map(|i| house(i, days)));
                route.push(stage(StageKind::Council, "Royal council", days));
                route.push(stage(StageKind::Assent, "Royal decree", 8));
            }
            Regime::Theocracy => {
                let clerics = p.chambers.len() < 2;
                if p.chambers.is_empty() {
                    route.push(stage(StageKind::Committee, "Scholars' review", days));
                }
                route.extend(houses.map(|i| house(i, days)));
                if clerics {
                    route.push(stage(StageKind::Council, "Council of scholars", days));
                }
                route.push(stage(StageKind::Assent, "Leader's approval", 8));
            }
            Regime::Personalist => {
                route.push(stage(StageKind::Council, "Inner circle", days));
                route.extend(houses.take(1).map(|i| house(i, 8)));
                route.push(stage(StageKind::Assent, "Leader's signature", 8));
            }
            Regime::Military => {
                route.push(stage(StageKind::Committee, "Staff review", days));
                route.push(stage(StageKind::Council, "Junta council", days));
                route.push(stage(StageKind::Assent, "Council order", 8));
            }
        }
        route
    }
    pub fn bill_route(&self, id: &CountryId, b: &Bill) -> Vec<Stage> {
        self.law_route(id, b.law, b.decree)
    }
    pub fn bill_stage(&self, id: &CountryId, b: &Bill) -> Stage {
        let mut route = self.bill_route(id, b);
        let at = usize::from(b.phase).min(route.len() - 1);
        route.swap_remove(at)
    }
    /// Days before a stage decides, for this bill.
    pub(super) fn stage_days(&self, b: &Bill, stage: &Stage) -> u32 {
        if b.urgent {
            (stage.days / 2).max(5)
        } else {
            stage.days
        }
    }

    /// After an election a semi-presidential country may find its two leaders at odds.
    pub(super) fn divide_executive(&mut self, content: &Content, id: &CountryId) {
        let c = &self.countries[id];
        let rival = content.country(id).and_then(|d| {
            d.parties
                .iter()
                .filter(|p| p.id != c.ruling_party && !c.coalition.contains(&p.id))
                .max_by_key(|p| (c.seats.get(&p.id).copied(), std::cmp::Reverse(p.id.clone())))
                .map(|p| p.id.clone())
        });
        let divided = self.polity(id).regime == Regime::SemiPresidential
            && self.roll(&format!("cohabitation:{}", id.0), 100) < 30;
        self.polity_mut(id).president = rival.filter(|_| divided);
    }

    // ---- Counting heads --------------------------------------------------------------

    /// Votes needed in a body for this law.
    fn votes_needed(&self, id: &CountryId, law: Statute, seats: i32) -> i32 {
        let elected = self.polity(id).regime.competitive();
        if law.category() == LawCategory::Rule {
            (2 * seats + 2) / 3
        } else if elected && constitutional(law) {
            (3 * seats + 4) / 5
        } else {
            seats / 2 + 1
        }
    }
    /// How a bench will vote and why. `side` marks a bill from outside the government.
    fn bench_reasons(
        &self,
        id: &CountryId,
        b: &Bill,
        bench: &BenchRef,
        governs: bool,
        side: bool,
    ) -> Reasons {
        let p = self.polity(id);
        let elected = p.regime.competitive();
        let mut out: Reasons = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        let own = match bench {
            BenchRef::Party(party) => self.party_stance(id, party, b.law),
            BenchRef::Group(k) => self
                .law_leanings(id, b.law)
                .iter()
                .find(|l| l.group == *k)
                .map_or(0, |l| l.lean * 45),
        };
        add("Their own view", own);
        let party = matches!(bench, BenchRef::Party(_));
        if party && !elected {
            // Assemblies of closed systems vote the way they were chosen to vote.
            if governs {
                add("Approved deputies", 60);
            } else {
                add("Deputies who want to stay deputies", 30);
            }
        } else if side {
            add(
                if governs {
                    "Not a government bill"
                } else {
                    "Their own side's bill"
                },
                if governs { -30 } else { 25 },
            );
        } else if governs {
            let discipline = match p.regime {
                _ if !party => 25,
                Regime::Presidential => 22,
                Regime::SemiPresidential => 34,
                _ => 42,
            };
            add("Loyal to the government", discipline);
        } else if party {
            let distance = match p.regime {
                Regime::Presidential => -8,
                Regime::SemiPresidential => -18,
                _ => -25,
            };
            add("Opposition benches", distance);
        }
        if !side {
            add("Momentum", b.momentum / 2);
            add("Legitimacy", (p.legitimacy - 50) / 5);
        }
        if b.deals.contains(bench) {
            add("A deal", 45);
        }
        let against = own < 0 || !governs;
        for c in &b.clauses {
            match c {
                Clause::Sunset if against => add("It runs out in five years", 14),
                Clause::Phased => add("It starts slowly", 8),
                Clause::Enforced if own < 0 => add("It will really be enforced", -10),
                Clause::PoisonPill => add("The wrecking amendment", -22),
                Clause::Exempt(k) => {
                    let ours = match bench {
                        BenchRef::Group(g) => g == k,
                        BenchRef::Party(party) => party_bloc(&party.0).contains(k),
                    };
                    if ours {
                        add("Their people are let off", 30);
                    }
                }
                _ => {}
            }
        }
        if b.compromise && own < 0 {
            add("Softened text", -own / 2);
        }
        if b.confidence {
            if governs {
                add("The government's life depends on it", 35);
            } else {
                add("A chance to bring the government down", -12);
            }
        }
        if b.urgent && !governs {
            add("Rushed through", -8);
        }
        if b.returned {
            add("Talks between the houses", 15);
        }
        out
    }
    /// Members of a closed council: mostly those in power, with the strong outsiders heard.
    fn council_seats(&self, id: &CountryId) -> Vec<(GroupKind, i32)> {
        let p = self.polity(id);
        let seats = match p.regime {
            Regime::SingleParty => 21,
            Regime::AbsoluteMonarchy => 15,
            Regime::Theocracy => 12,
            Regime::Military => 11,
            _ => 9,
        };
        let clout = p.clout();
        let weights: Vec<i64> = GroupKind::ALL
            .iter()
            .map(|k| {
                let c = i64::from(clout[*k as usize]);
                match (p.governs(*k), c) {
                    (true, _) => c * 3 + 5,
                    (false, 12..) => c,
                    _ => 0,
                }
            })
            .collect();
        GroupKind::ALL
            .iter()
            .copied()
            .zip(apportion(seats, &weights))
            .filter(|(_, n)| *n > 0)
            .collect()
    }
    /// Count heads for the body that votes at this stage. `None` where nobody votes.
    pub fn head_count(&self, id: &CountryId, b: &Bill, stage: &Stage) -> Option<HeadCount> {
        self.count_heads(id, b, stage, false)
    }
    fn count_heads(
        &self,
        id: &CountryId,
        b: &Bill,
        stage: &Stage,
        side: bool,
    ) -> Option<HeadCount> {
        let p = self.polity(id);
        let c = &self.countries[id];
        let benches: Vec<(BenchRef, i32, bool)> = match stage.kind {
            StageKind::House => p
                .chambers
                .get(stage.house)?
                .benches
                .iter()
                .map(|x| {
                    let governs = x.party == c.ruling_party || c.coalition.contains(&x.party);
                    (BenchRef::Party(x.party.clone()), x.seats, governs)
                })
                .collect(),
            StageKind::Council => self
                .council_seats(id)
                .into_iter()
                .map(|(k, n)| (BenchRef::Group(k), n, p.governs(k)))
                .collect(),
            _ => return None,
        };
        let benches: Vec<BenchCount> = benches
            .into_iter()
            .map(|(bench, seats, governs)| {
                let reasons = self.bench_reasons(id, b, &bench, governs, side);
                let stance = total(&reasons).clamp(-100, 100);
                let undecided = seats * (36 - stance.abs() / 2).clamp(2, 36) / 100;
                let settled = seats - undecided;
                let yes = settled * (50 + stance).clamp(2, 98) / 100;
                BenchCount {
                    bench,
                    seats,
                    yes,
                    no: settled - yes,
                    undecided,
                    governs,
                    stance,
                    reasons,
                }
            })
            .collect();
        let sum = |f: fn(&BenchCount) -> i32| benches.iter().map(f).sum::<i32>();
        let seats = sum(|b| b.seats);
        let need = self.votes_needed(id, b.law, seats);
        let (yes, no, undecided) = (sum(|b| b.yes), sum(|b| b.no), sum(|b| b.undecided));
        // The tally only rises with luck, so the odds are where it first falls short.
        let (mut low, mut high) = (0, 100);
        while low < high {
            let middle = (low + high) / 2;
            if tally(&benches, seats, middle) >= need {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        Some(HeadCount {
            name: stage.name.clone(),
            seats,
            need,
            yes,
            no,
            undecided,
            benches,
            chance: 100 - low,
        })
    }
    /// Hold a vote. Members are counted by bench; the undecided and a few strays settle it.
    fn divide(&mut self, id: &CountryId, law: Statute, count: &HeadCount, key: &str) -> Division {
        let luck = self.roll(&format!("division:{key}:{}", id.0), 100);
        let yes = tally(&count.benches, count.seats, luck);
        let division = Division {
            day: self.day,
            law,
            body: count.name.clone(),
            yes,
            no: count.seats - yes,
            need: count.need,
            passed: yes >= count.need,
        };
        let p = self.polity_mut(id);
        if p.divisions.len() >= DIVISIONS {
            p.divisions.remove(0);
        }
        p.divisions.push(division.clone());
        division
    }

    // ---- The way ahead -----------------------------------------------------------------

    /// Chance that a stage lets this bill pass at its next decision, and the chance it is thrown back.
    pub(super) fn stage_odds(&self, id: &CountryId, b: &Bill, stage: &Stage) -> BillOdds {
        let certain = |label: &str| BillOdds {
            advance: 100,
            reasons: vec![(label.into(), 100)],
            ..Default::default()
        };
        match stage.kind {
            StageKind::Drafting | StageKind::Committee => self.odds(id, b),
            StageKind::House | StageKind::Council => {
                let Some(count) = self.count_heads(id, b, stage, false) else {
                    return certain("Nobody sits here");
                };
                let mut reasons: Reasons = vec![];
                for bench in &count.benches {
                    reasons.push((self.bench_label(id, &bench.bench), bench.yes));
                }
                reasons.push(("Undecided who lean your way".into(), {
                    let half = tally(&count.benches, count.seats, 50);
                    half - count.yes
                }));
                reasons.push(("Votes needed".into(), -count.need));
                BillOdds {
                    advance: count.chance,
                    debate: 0,
                    stall: 100 - count.chance,
                    reasons,
                    backing: count.yes - count.no,
                }
            }
            StageKind::Ratification => {
                let reasons = self.referendum_reasons(id, b.law);
                let advance = total(&reasons).clamp(10, 90);
                BillOdds {
                    advance,
                    debate: 0,
                    stall: 100 - advance,
                    reasons,
                    backing: 0,
                }
            }
            StageKind::Assent => match self.polity(id).cohabitation() {
                Some(party) if !b.returned && !b.decree => {
                    let view = self.party_stance(id, party, b.law);
                    let advance = (70 + view / 2).clamp(20, 100);
                    BillOdds {
                        advance,
                        debate: 0,
                        stall: 100 - advance,
                        reasons: vec![
                            ("A president from another party".into(), 70),
                            ("Their view of the law".into(), view / 2),
                        ],
                        backing: 0,
                    }
                }
                _ => certain("A formality"),
            },
        }
    }
    /// Short local name of a bench, without the campaign's content at hand.
    fn bench_label(&self, id: &CountryId, bench: &BenchRef) -> String {
        match bench {
            BenchRef::Group(k) => self.group_name(id, *k).into(),
            BenchRef::Party(party) => {
                let c = &self.countries[id];
                if party == &c.ruling_party {
                    "Leading party".into()
                } else if c.coalition.contains(party) {
                    "Coalition partner".into()
                } else if party == &others(id) {
                    "Independents and others".into()
                } else {
                    "An opposition party".into()
                }
            }
        }
    }
    /// Local name of a bench as players see it.
    pub fn bench_name(&self, content: &Content, id: &CountryId, bench: &BenchRef) -> String {
        match bench {
            BenchRef::Group(k) => self.group_name(id, *k).into(),
            BenchRef::Party(party) => self.party_name(content, id, party),
        }
    }
    /// Odds of the whole journey if this law were proposed today.
    pub fn law_outlook(&self, id: &CountryId, law: Statute) -> Outlook {
        let day = self.day;
        self.outlook(id, &Bill::new(law, day, day))
    }
    /// Odds of what is left of the journey of a bill under way.
    pub fn bill_outlook(&self, id: &CountryId) -> Option<Outlook> {
        let b = self.polity(id).bill.as_ref()?;
        Some(self.outlook(id, b))
    }
    fn outlook(&self, id: &CountryId, b: &Bill) -> Outlook {
        let stages: Vec<(Stage, BillOdds)> = self
            .bill_route(id, b)
            .into_iter()
            .map(|s| {
                let odds = self.stage_odds(id, b, &s);
                (s, odds)
            })
            .collect();
        // Walk backwards: chance of success from each stage with 0, 1 or 2 stalls behind it.
        let mut next = [10_000_i32; MAX_STALLS as usize];
        let mut days = 0;
        for (i, (s, o)) in stages.iter().enumerate().rev() {
            if i < usize::from(b.phase) {
                break;
            }
            let mut here = [0; MAX_STALLS as usize];
            let settle = (o.advance + o.stall).max(1);
            days += self.stage_days(b, s) * 100 / settle as u32;
            for stalls in (0..here.len()).rev() {
                let pass = o.advance * 100 / settle * next[stalls] / 100;
                let miss = 100 - o.advance * 100 / settle;
                let again = match s.kind {
                    StageKind::Drafting | StageKind::Committee => {
                        here.get(stalls + 1).copied().unwrap_or(0)
                    }
                    StageKind::House if s.house > 0 || !self.polity(id).regime.competitive() => {
                        match self.polity(id).chambers[s.house].power {
                            ChamberPower::Equal if b.returned => 0,
                            ChamberPower::Equal => pass / 2,
                            _ => next[stalls],
                        }
                    }
                    StageKind::House | StageKind::Council => {
                        here.get(stalls + 2).copied().unwrap_or(0)
                    }
                    StageKind::Ratification => 0,
                    StageKind::Assent => next[stalls] * 3 / 4,
                };
                here[stalls] = pass + miss * again / 100;
            }
            next = here;
        }
        Outlook {
            chance: next[b.stalls.clamp(0, MAX_STALLS - 1) as usize] / 100,
            days,
            stages: stages.into_iter().map(|(s, o)| (s, o.advance)).collect(),
        }
    }

    // ---- Decisions -----------------------------------------------------------------------

    /// Decide a stage where people vote or sign. Drafts and committees are handled elsewhere.
    pub(super) fn decide_stage(&mut self, content: &Content, id: &CountryId, bill: &Bill) {
        let stage = self.bill_stage(id, bill);
        let day = self.day;
        let title = bill.law.label();
        match stage.kind {
            StageKind::House | StageKind::Council => {
                let count = self.head_count(id, bill, &stage).expect("a voting body");
                let power = self
                    .polity(id)
                    .chambers
                    .get(stage.house)
                    .filter(|_| stage.kind == StageKind::House)
                    .map_or(ChamberPower::Equal, |c| c.power);
                let first = stage.house == 0;
                if count.chance < 12 && power == ChamberPower::Equal && first && !bill.confidence {
                    let b = self.polity_mut(id).bill.as_mut().expect("bill");
                    b.stalls += 1;
                    b.pushed = false;
                    b.next_review = CampaignDay::new(day.units() + 21);
                    let stalls = b.stalls;
                    if stalls >= MAX_STALLS {
                        self.fail_bill(
                            id,
                            &format!("{title} is dropped. The votes were never there."),
                        );
                    } else {
                        self.record_politics(
                            id,
                            true,
                            format!(
                                "The vote on {} is put off: the numbers are not there.",
                                lower(title)
                            ),
                        );
                    }
                    return;
                }
                let d = self.divide(id, bill.law, &count, "bill");
                let result = format!("{} to {}", d.yes, d.no);
                if d.passed {
                    if bill.confidence && first {
                        self.group_remember(id, MemoryTopic::Legitimacy, 5, 365, "Confidence won");
                    }
                    self.advance_bill(
                        content,
                        id,
                        format!("{}: {} votes for {}.", stage.name, result, lower(title)),
                    );
                } else if power != ChamberPower::Equal {
                    let advisory = power == ChamberPower::Advisory;
                    let text = if advisory {
                        format!(
                            "{} advises against {}, {result}. It goes on.",
                            stage.name,
                            lower(title)
                        )
                    } else {
                        format!(
                            "{} rejects {}, {result}. It can only delay the law, by 90 days.",
                            stage.name,
                            lower(title)
                        )
                    };
                    self.advance_bill(content, id, text);
                    if !advisory && let Some(b) = &mut self.polity_mut(id).bill {
                        b.next_review = CampaignDay::new(day.units() + 90);
                    }
                } else if !first {
                    if bill.returned {
                        self.fail_bill(
                            id,
                            &format!(
                                "{} rejects {} again, {result}. The bill is dead.",
                                stage.name,
                                lower(title)
                            ),
                        );
                        return;
                    }
                    // Both houses must agree, so the text goes back for talks.
                    let b = self.polity_mut(id).bill.as_mut().expect("bill");
                    b.phase -= 1;
                    b.returned = true;
                    b.pushed = false;
                    b.next_review = CampaignDay::new(day.units() + 30);
                    self.record_politics(
                        id,
                        true,
                        format!(
                            "{} rejects {}, {result}. The two houses look for a common text.",
                            stage.name,
                            lower(title)
                        ),
                    );
                } else if bill.confidence {
                    self.fail_bill(
                        id,
                        &format!("{title} is defeated, {result}, and the government with it."),
                    );
                    self.group_remember(id, MemoryTopic::Legitimacy, -12, 365, "Confidence lost");
                    self.call_early_election(id);
                    let place = super::super::views::name(content, id);
                    self.world_politics(
                        id,
                        &format!("The government of {place} loses a vote of confidence."),
                    );
                } else {
                    let days = self.stage_days(bill, &stage);
                    let b = self.polity_mut(id).bill.as_mut().expect("bill");
                    b.stalls += 2;
                    b.pushed = false;
                    b.next_review = CampaignDay::new(day.units() + days);
                    let dead = b.stalls >= MAX_STALLS;
                    if dead {
                        self.fail_bill(
                            id,
                            &format!("{title} is defeated, {result}. The bill is dead."),
                        );
                    } else {
                        self.record_politics(
                            id,
                            true,
                            format!("{title} is defeated, {result}. One more defeat kills it."),
                        );
                    }
                }
            }
            StageKind::Ratification => {
                self.count_referendum(content, id, bill);
            }
            _ => {
                let odds = self.stage_odds(id, bill, &stage).advance;
                if self.roll(&format!("assent:{}", id.0), 100) < odds {
                    self.advance_bill(content, id, format!("{title} is signed."));
                } else {
                    let b = self.polity_mut(id).bill.as_mut().expect("bill");
                    b.returned = true;
                    b.pushed = false;
                    b.next_review = CampaignDay::new(day.units() + 30);
                    self.record_politics(
                        id,
                        true,
                        format!(
                            "The president sends {} back and asks for a second reading.",
                            lower(title)
                        ),
                    );
                }
            }
        }
    }
    /// Move a bill to its next stop, or onto the statute book.
    pub(super) fn advance_bill(&mut self, content: &Content, id: &CountryId, text: String) {
        let day = self.day;
        let Some(mut bill) = self.polity(id).bill.clone() else {
            return;
        };
        let route = self.bill_route(id, &bill);
        bill.phase += 1;
        bill.pushed = false;
        bill.momentum /= 2;
        let Some(stage) = route.get(usize::from(bill.phase)) else {
            self.record_politics(id, false, text);
            self.polity_mut(id).bill = None;
            self.enact(content, id, &bill);
            return;
        };
        bill.next_review = CampaignDay::new(day.units() + self.stage_days(&bill, stage));
        self.polity_mut(id).bill = Some(bill);
        self.record_politics(id, false, text);
    }
    /// Opponents use the rule book: they talk, or they add a clause nobody can live with.
    pub(super) fn harass_bill(&mut self, id: &CountryId) {
        let Some(b) = self.polity(id).bill.as_ref() else {
            return;
        };
        let odds = self.odds(id, b);
        let foes: i32 = self
            .law_leanings(id, b.law)
            .iter()
            .filter(|l| l.lean < 0)
            .map(|l| l.clout * -l.lean)
            .sum();
        let (law, elected) = (b.law, self.polity(id).regime.competitive());
        let idle = b.delaying == 0 && !b.urgent;
        let poisoned = b.clauses.contains(&Clause::PoisonPill);
        let roll = self.roll(&format!("tactics:{}", id.0), 100);
        let title = lower(law.label());
        if !poisoned && roll < (foes / 5).min(12) {
            let b = self.polity_mut(id).bill.as_mut().expect("bill");
            b.clauses.push(Clause::PoisonPill);
            b.clauses.sort_unstable();
            self.record_politics(
                id,
                true,
                if elected {
                    format!("Opponents attach a wrecking amendment to {title}.")
                } else {
                    format!("Someone has quietly changed the draft of {title}.")
                },
            );
        } else if idle && odds.advance < 60 && roll >= 100 - (foes / 4).min(14) {
            self.polity_mut(id).bill.as_mut().expect("bill").delaying = 2;
            self.record_politics(
                id,
                true,
                if elected {
                    format!("The opposition talks {title} into the night.")
                } else {
                    format!("The files on {title} have gone missing for a while.")
                },
            );
        }
    }

    // ---- Bills the government did not write -----------------------------------------------

    /// Every so often a member, the opposition or a rival faction tables a law of its own.
    pub(super) fn table_side_bill(&mut self, id: &CountryId) {
        let p = self.polity(id);
        if p.side_bill.is_some()
            || p.transition.is_some()
            || p.upheaval.is_some()
            || p.cooldowns.contains_key("side bill")
            || self.roll(&format!("side:{}", id.0), 100) >= 5
        {
            return;
        }
        let elected = p.regime.competitive();
        let clout = p.clout();
        let mut best: Option<(i32, Statute, GroupKind)> = None;
        for d in &STATUTES {
            if d.category == LawCategory::Rule
                || p.has(d.law)
                || elected && d.law.repressive()
                || p.cooldowns.contains_key(&law_key(d.category))
                || p.bill
                    .as_ref()
                    .is_some_and(|b| b.law.category() == d.category)
                || p.law_open(d.law).is_err()
            {
                continue;
            }
            let friend = self
                .law_leanings(id, d.law)
                .into_iter()
                .filter(|l| l.lean > 0 && !l.governs)
                .max_by_key(|l| (l.lean * clout[l.group as usize], std::cmp::Reverse(l.group)));
            let Some(l) = friend else { continue };
            let wear = (p.law_years(d.category, self.day) - WEAR_YEARS).clamp(0, 8);
            let score = l.lean * l.clout
                + wear
                + self.roll(&format!("side:{}:{}", id.0, d.law.label()), 25);
            if best.is_none_or(|(v, _, _)| score > v) {
                best = Some((score, d.law, l.group));
            }
        }
        let Some((_, law, sponsor)) = best else {
            return;
        };
        let day = self.day;
        self.polity_mut(id).side_bill = Some(SideBill {
            law,
            sponsor,
            started: day,
            next: CampaignDay::new(day.units() + 75),
            passed: false,
            share: 0,
        });
        let who = self.group_name(id, sponsor);
        self.record_politics(
            id,
            true,
            if elected {
                format!(
                    "Members close to {who} table a bill of their own: {}.",
                    lower(law.label())
                )
            } else {
                format!(
                    "A faction around {who} circulates its own draft: {}.",
                    lower(law.label())
                )
            },
        );
    }
    /// The bodies that would vote on a bill from outside the government, with the count today.
    pub fn side_counts(&self, id: &CountryId) -> Vec<HeadCount> {
        let p = self.polity(id);
        let Some(s) = &p.side_bill else { return vec![] };
        let b = Bill::new(s.law, s.started, s.next);
        self.law_route(id, s.law, false)
            .iter()
            .filter(|stage| {
                stage.kind == StageKind::Council
                    || stage.kind == StageKind::House
                        && p.chambers[stage.house].power == ChamberPower::Equal
            })
            .filter_map(|stage| self.count_heads(id, &b, stage, true))
            .collect()
    }
    /// Close a side bill without a law.
    pub(super) fn drop_side_bill(&mut self, id: &CountryId) {
        self.polity_mut(id).side_bill = None;
        self.set_politics_cooldown(id, "side bill".into(), 300);
    }
    pub(super) fn review_side_bill(&mut self, content: &Content, id: &CountryId) {
        let Some(s) = self.polity(id).side_bill.clone() else {
            return;
        };
        let p = self.polity(id);
        if p.has(s.law) || p.law_open(s.law).is_err() || p.upheaval.is_some() {
            self.drop_side_bill(id);
            return;
        }
        if s.next > self.day {
            return;
        }
        if s.passed {
            // Unsigned and not vetoed: it stands.
            self.enact_side_bill(content, id, &s);
            return;
        }
        let title = lower(s.law.label());
        let mut share = 100;
        for (i, count) in self.side_counts(id).into_iter().enumerate() {
            let d = self.divide(id, s.law, &count, &format!("side{i}"));
            share = share.min(d.yes * 100 / count.seats);
            if !d.passed {
                self.drop_side_bill(id);
                self.group_remember(
                    id,
                    MemoryTopic::Group(s.sponsor),
                    -2,
                    180,
                    "Our bill was lost",
                );
                self.record_politics(
                    id,
                    false,
                    format!(
                        "{}: the outsiders' bill for {title} fails, {} to {}.",
                        d.body, d.yes, d.no
                    ),
                );
                return;
            }
        }
        if self.polity(id).executive_orders() {
            let next = CampaignDay::new(self.day.units() + 14);
            let side = self.polity_mut(id).side_bill.as_mut().expect("side bill");
            side.passed = true;
            side.share = share;
            side.next = next;
            self.record_politics(
                id,
                true,
                format!("A bill the president never asked for lands on the desk: {title}."),
            );
        } else {
            self.enact_side_bill(content, id, &s);
        }
    }
    fn enact_side_bill(&mut self, content: &Content, id: &CountryId, s: &SideBill) {
        self.drop_side_bill(id);
        // A government bill in the same field has lost its point.
        if self
            .polity(id)
            .bill
            .as_ref()
            .is_some_and(|b| b.law.category() == s.law.category())
        {
            self.fail_bill(id, "The government's own bill is overtaken.");
        }
        self.record_politics(
            id,
            true,
            format!(
                "A law passes against the government's wishes: {}.",
                lower(s.law.label())
            ),
        );
        self.group_remember(id, MemoryTopic::Legitimacy, -2, 180, "Outvoted");
        let bill = Bill::new(s.law, s.started, s.next);
        self.enact(content, id, &bill);
    }
}
/// Votes in favour when luck is `luck` percent. Never falls as luck rises.
fn tally(benches: &[BenchCount], seats: i32, luck: i32) -> i32 {
    let firm: i32 = benches
        .iter()
        .map(|b| b.yes + b.undecided * (50 + b.stance / 2 + (luck - 50) / 2).clamp(0, 100) / 100)
        .sum();
    // A few members are ill, stubborn or bribed with a bridge.
    (firm + seats * (luck - 50) * 8 / 10_000).clamp(0, seats)
}
