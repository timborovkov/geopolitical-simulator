//! Breakthroughs, setbacks and quarrels in the laboratories: one short decision at a
//! time, with the price and the odds of each answer.
use super::*;
use EffectKind as K;
use LabChange::*;

simple_enum!(
    MomentKind { Breakthrough => "A result nobody expected", Setback => "The prototype is on fire",
        Poaching => "A letter from a foreign laboratory", Ethics => "The ethics board says no",
        Overrun => "Over budget, naturally", Milestone => "Ahead of the plan" }
);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabChange {
    /// Percent of the whole task gained or lost.
    Work(i32),
    /// Days gained (negative) or lost on a great project.
    Delay(i32),
    Give(EffectKind, i32),
    /// Chance in percent of the first list, otherwise the second.
    Gamble(i32, &'static [LabChange], &'static [LabChange]),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MomentOption {
    pub label: &'static str,
    pub text: &'static str,
    pub changes: &'static [LabChange],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LabMoment {
    pub id: u64,
    pub kind: MomentKind,
    /// Technology or great project concerned.
    pub subject: String,
    pub day: CampaignDay,
    pub expires: CampaignDay,
}
const fn o(label: &'static str, text: &'static str, changes: &'static [LabChange]) -> MomentOption {
    MomentOption {
        label,
        text,
        changes,
    }
}
impl MomentKind {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Breakthrough => "lightbulb",
            Self::Setback => "fire",
            Self::Poaching => "envelope",
            Self::Ethics => "scales",
            Self::Overrun => "receipt",
            Self::Milestone => "flag_banner",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Breakthrough => {
                "The night team ran the test again to be sure, and then a third time because it was fun."
            }
            Self::Setback => {
                "Nobody is hurt. The prototype, the ceiling and the schedule are less lucky."
            }
            Self::Poaching => {
                "Your best people have been offered more money, better weather and a parking space."
            }
            Self::Ethics => {
                "Twelve wise people have read the proposal. Eleven have questions and one has resigned."
            }
            Self::Overrun => {
                "The original estimate has been found. It was written on the back of a lunch menu."
            }
            Self::Milestone => {
                "A great project is early. The auditors have been called to find out why."
            }
        }
    }
    /// The first answer costs nothing up front; silence counts as choosing it.
    pub fn options(self) -> &'static [MomentOption] {
        match self {
            Self::Breakthrough => {
                const A: &[MomentOption] = &[
                    o(
                        "Publish it",
                        "The world reads your name.",
                        &[Work(12), Give(K::Prestige, 2)],
                    ),
                    o(
                        "Keep it in the safe",
                        "Nobody else needs to know yet.",
                        &[Work(25)],
                    ),
                    o(
                        "Sell the patent",
                        "The Treasury is suddenly fond of science.",
                        &[Work(6), Give(K::Cash, 5)],
                    ),
                ];
                A
            }
            Self::Setback => {
                const A: &[MomentOption] = &[
                    o(
                        "Start that part again",
                        "Slowly, and further from the curtains.",
                        &[Work(-15)],
                    ),
                    o(
                        "Pay for a new one",
                        "The same again, with a sprinkler.",
                        &[Give(K::Cash, -4)],
                    ),
                    o(
                        "Carry on regardless",
                        "It was probably the only faulty part.",
                        &[Gamble(50, &[Work(8)], &[Work(-28), Give(K::Approval, -1)])],
                    ),
                ];
                A
            }
            Self::Poaching => {
                const A: &[MomentOption] = &[
                    o(
                        "Wish them luck",
                        "They will remember you kindly.",
                        &[Work(-10), Give(K::Prestige, 1)],
                    ),
                    o(
                        "Match the offer",
                        "Including the parking space.",
                        &[Give(K::Cash, -3), Work(4)],
                    ),
                    o(
                        "Lose their passports",
                        "An unfortunate clerical matter.",
                        &[Gamble(60, &[Work(4)], &[Work(-10), Give(K::Prestige, -3)])],
                    ),
                ];
                A
            }
            Self::Ethics => {
                const A: &[MomentOption] = &[
                    o(
                        "Listen to them",
                        "Slower, and easier to defend.",
                        &[Work(-10), Give(K::Approval, 1)],
                    ),
                    o(
                        "Overrule them",
                        "History will judge. So will the newspapers.",
                        &[Gamble(65, &[Work(12)], &[Work(12), Give(K::Approval, -3)])],
                    ),
                ];
                A
            }
            Self::Overrun => {
                const A: &[MomentOption] = &[
                    o(
                        "Stretch it out",
                        "Later, then. Everything is later.",
                        &[Delay(180)],
                    ),
                    o(
                        "Pay the difference",
                        "The invoice is long and very confident.",
                        &[Give(K::Cash, -6)],
                    ),
                    o(
                        "Cut the corners",
                        "Nobody looks at the back.",
                        &[Gamble(55, &[], &[Delay(330), Give(K::Prestige, -2)])],
                    ),
                ];
                A
            }
            Self::Milestone => {
                const A: &[MomentOption] = &[
                    o(
                        "Press on",
                        "Do not tell anyone. It might stop.",
                        &[Delay(-120)],
                    ),
                    o(
                        "Invite the cameras",
                        "A ribbon, a speech, a small orchestra.",
                        &[Give(K::Prestige, 2), Give(K::Approval, 1)],
                    ),
                ];
                A
            }
        }
    }
}
fn change_text(content: &Content, id: &CountryId, c: &LabChange) -> String {
    match c {
        Work(v) if *v < 0 => format!("−{}% of the work", -v),
        Work(v) => format!("+{v}% of the work"),
        Delay(v) if *v < 0 => format!("{} days earlier", -v),
        Delay(v) => format!("{v} days later"),
        Give(kind, amount) => effect_text(
            content,
            id,
            &Effect {
                kind: *kind,
                amount: *amount,
                days: None,
                target: None,
            },
        ),
        Gamble(chance, good, bad) => {
            let list = |changes: &[LabChange]| {
                if changes.is_empty() {
                    "nothing happens".to_string()
                } else {
                    changes
                        .iter()
                        .map(|c| change_text(content, id, c))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            };
            format!("{chance}% chance: {}. Otherwise: {}", list(good), list(bad))
        }
    }
}
impl MomentOption {
    /// What the answer does, in plain words, odds included.
    pub fn lines(&self, content: &Content, id: &CountryId) -> Vec<String> {
        self.changes
            .iter()
            .map(|c| change_text(content, id, c))
            .collect()
    }
    /// Basis points of GDP the answer costs at once.
    fn price(&self) -> i32 {
        self.changes
            .iter()
            .map(|c| match c {
                Give(K::Cash, v) if *v < 0 => -v,
                _ => 0,
            })
            .sum()
    }
}
/// Days between two such moments in one country, and until silence is an answer.
const MOMENT_GAP: u32 = 240;
pub const MOMENT_DAYS: u32 = 45;

impl World {
    /// Name of what a moment is about.
    pub fn moment_subject(m: &LabMoment) -> &'static str {
        tech(&m.subject)
            .map(|t| t.name)
            .or_else(|| project(&m.subject).map(|p| p.name))
            .unwrap_or("the laboratory")
    }
    pub(super) fn draw_moments(&mut self, content: &Content, ids: &[CountryId]) {
        let today = self.day.units();
        for id in ids {
            let r = &self.st().industry.nations[id].research;
            if r.moment.is_some()
                || today < 90
                || r.last_moment
                    .is_some_and(|d| today - d.units() < MOMENT_GAP)
                || self.roll(&format!("moment:{}", id.0), 100) >= 14
            {
                continue;
            }
            let mut subjects: Vec<(bool, String)> =
                r.active.iter().map(|a| (false, a.tech.clone())).collect();
            subjects.extend(r.projects.iter().map(|p| (true, p.project.clone())));
            if subjects.is_empty() {
                continue;
            }
            let pick = self.roll(&format!("moment:what:{}", id.0), subjects.len() as i32);
            let (great, subject) = subjects.swap_remove(pick as usize);
            let draw = self.roll(&format!("moment:kind:{}", id.0), 100);
            let delicate = tech(&subject).is_some_and(|t| {
                matches!(
                    t.branch,
                    TechBranch::Medicine | TechBranch::Food | TechBranch::Computing
                )
            });
            let kind = match draw {
                0..50 if great => MomentKind::Overrun,
                _ if great => MomentKind::Milestone,
                0..40 => MomentKind::Breakthrough,
                40..68 => MomentKind::Setback,
                68..84 if delicate => MomentKind::Ethics,
                _ => MomentKind::Poaching,
            };
            let moment = LabMoment {
                id: self.st_mut().allocate(),
                kind,
                subject,
                day: self.day,
                expires: CampaignDay::new(today + MOMENT_DAYS),
            };
            let day = self.day;
            let title = Self::moment_subject(&moment);
            let r = self.research_mut(id);
            r.last_moment = Some(day);
            r.moment = Some(moment);
            if id == &self.player {
                self.event(id, true, format!("{}: {}.", title, kind.label()));
            } else {
                self.settle_moment_for(content, id);
            }
        }
    }
    /// Cabinets the player does not run answer at once, each in its own manner.
    fn settle_moment_for(&mut self, content: &Content, id: &CountryId) {
        let Some(m) = self.st().industry.nations[id].research.moment.clone() else {
            return;
        };
        let rich = self.cash_reserve(content, id, 300) > 0;
        let bold = self.assertiveness(content, id) >= 45;
        let options = m.kind.options();
        let choice = options
            .iter()
            .position(|o| {
                (o.price() > 0 && rich) || bold && o.changes.iter().any(|c| matches!(c, Gamble(..)))
            })
            .unwrap_or(self.roll(&format!("moment:answer:{}", id.0), 2) as usize);
        let choice = if options[choice].price() > 0 && !rich {
            0
        } else {
            choice
        };
        self.answer_moment(content, id, choice);
    }
    pub(super) fn moment_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        moment: u64,
        option: usize,
        q: &mut Quote,
    ) -> Result<(), String> {
        let r = &self.st().industry.nations[actor].research;
        let m = r
            .moment
            .as_ref()
            .filter(|m| m.id == moment)
            .ok_or("That question has been settled.")?;
        let o = m.kind.options().get(option).ok_or("Unknown answer.")?;
        q.cash = Money(bps(content, actor, o.price()));
        q.lines = o.lines(content, actor);
        Ok(())
    }
    pub(super) fn answer_moment(&mut self, content: &Content, id: &CountryId, option: usize) {
        let Some(m) = self.research_mut(id).moment.take() else {
            return;
        };
        let Some(o) = m.kind.options().get(option) else {
            return;
        };
        let title = Self::moment_subject(&m);
        let mut said = vec![];
        let mut waiting: Vec<LabChange> = o.changes.iter().rev().copied().collect();
        while let Some(c) = waiting.pop() {
            match c {
                Gamble(chance, good, bad) => {
                    let won = self.roll(&format!("gamble:{}:{}", id.0, m.id), 100) < chance;
                    said.push(if won { "it paid off" } else { "it went wrong" }.to_string());
                    waiting.extend(if won { good } else { bad }.iter().rev());
                    continue;
                }
                Work(v) => self.shift_work(id, &m.subject, v),
                Delay(v) => {
                    if let Some(run) = self
                        .research_mut(id)
                        .projects
                        .iter_mut()
                        .find(|r| r.project == m.subject)
                    {
                        run.need = (run.need + i64::from(v) * 100).max(run.done + 100);
                    }
                }
                Give(kind, amount) => self.apply_effects(
                    content,
                    id,
                    &[Effect {
                        kind,
                        amount,
                        days: None,
                        target: None,
                    }],
                    "Laboratories",
                ),
            }
            said.push(change_text(content, id, &c));
        }
        if said.is_empty() {
            said.push("nothing changes".into());
        }
        self.event(
            id,
            false,
            format!("{title}: \"{}\" ({}).", o.label, said.join(", ")),
        );
    }
    /// Move the work on one technology by a share of all it needs.
    pub(super) fn shift_work(&mut self, id: &CountryId, key: &str, percent: i32) {
        let Some(t) = tech(key) else {
            return;
        };
        let step = self.research_cost(id, t).0 * i64::from(percent) / 100;
        let r = self.research_mut(id);
        if r.known.contains(key) {
            return;
        }
        match r.active.iter_mut().find(|a| a.tech == key) {
            Some(a) => a.done = (a.done + step).max(0),
            None => {
                let v = r.shelved.entry(key.into()).or_insert(0);
                *v = (*v + step).max(0);
            }
        }
    }
}
