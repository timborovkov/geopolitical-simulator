//! Breakthroughs, setbacks and quarrels in the laboratories: one short decision at a
//! time, with the price and the odds of each answer.
use super::*;
use EffectKind as K;
use LabChange::*;

simple_enum!(
    MomentKind { Breakthrough => "An unexpected result", Setback => "Prototype lost in a fire",
        Poaching => "Staff offered jobs abroad", Ethics => "Objection from the ethics board",
        Overrun => "Project over budget", Milestone => "Project ahead of schedule" }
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
                "A test has given a far better result than expected. Repeated trials confirm it, and the team asks how to use it."
            }
            Self::Setback => {
                "A fire has destroyed the prototype. Nobody was hurt, but part of the work must be repeated or replaced."
            }
            Self::Poaching => {
                "A foreign laboratory has offered several of your leading researchers higher pay and better conditions."
            }
            Self::Ethics => {
                "The ethics board has raised serious objections to the research and asks for changes before it continues."
            }
            Self::Overrun => {
                "The work costs far more than the original estimate. The project needs more money, more time or a smaller design."
            }
            Self::Milestone => {
                "A great project is ahead of schedule. The team can keep up the pace or present its progress to the public."
            }
        }
    }
    /// The first answer costs nothing up front; silence counts as choosing it.
    pub fn options(self) -> &'static [MomentOption] {
        match self {
            Self::Breakthrough => {
                const A: &[MomentOption] = &[
                    o(
                        "Publish the result",
                        "Share the result and gain recognition abroad.",
                        &[Work(12), Give(K::Prestige, 2)],
                    ),
                    o(
                        "Keep it secret",
                        "Use the result at home and tell no one else.",
                        &[Work(25)],
                    ),
                    o(
                        "Sell the patent",
                        "Earn money now and give up part of the lead.",
                        &[Work(6), Give(K::Cash, 5)],
                    ),
                ];
                A
            }
            Self::Setback => {
                const A: &[MomentOption] = &[
                    o(
                        "Repeat the lost work",
                        "Accept the delay and improve fire safety.",
                        &[Work(-15)],
                    ),
                    o(
                        "Pay for a replacement",
                        "Build a new prototype at once, at extra cost.",
                        &[Give(K::Cash, -4)],
                    ),
                    o(
                        "Continue without repairs",
                        "Save time, at the risk that other parts are damaged too.",
                        &[Gamble(50, &[Work(8)], &[Work(-28), Give(K::Approval, -1)])],
                    ),
                ];
                A
            }
            Self::Poaching => {
                const A: &[MomentOption] = &[
                    o(
                        "Let them go",
                        "Lose their skills but gain goodwill abroad.",
                        &[Work(-10), Give(K::Prestige, 1)],
                    ),
                    o(
                        "Match the offer",
                        "Raise their pay and keep the team together.",
                        &[Give(K::Cash, -3), Work(4)],
                    ),
                    o(
                        "Withhold their passports",
                        "Force them to stay, at the risk of an international scandal.",
                        &[Gamble(60, &[Work(4)], &[Work(-10), Give(K::Prestige, -3)])],
                    ),
                ];
                A
            }
            Self::Ethics => {
                const A: &[MomentOption] = &[
                    o(
                        "Follow its advice",
                        "Work more slowly and keep public trust.",
                        &[Work(-10), Give(K::Approval, 1)],
                    ),
                    o(
                        "Overrule the board",
                        "Press on faster, at the risk of public anger.",
                        &[Gamble(65, &[Work(12)], &[Work(12), Give(K::Approval, -3)])],
                    ),
                ];
                A
            }
            Self::Overrun => {
                const A: &[MomentOption] = &[
                    o(
                        "Extend the schedule",
                        "Finish later and spend no more than planned.",
                        &[Delay(180)],
                    ),
                    o(
                        "Pay the difference",
                        "Cover the extra cost and keep the schedule.",
                        &[Give(K::Cash, -6)],
                    ),
                    o(
                        "Reduce the safety margins",
                        "Save time and money, at the risk of a costly failure.",
                        &[Gamble(55, &[], &[Delay(330), Give(K::Prestige, -2)])],
                    ),
                ];
                A
            }
            Self::Milestone => {
                const A: &[MomentOption] = &[
                    o(
                        "Keep up the pace",
                        "Finish several months early.",
                        &[Delay(-120)],
                    ),
                    o(
                        "Invite the press",
                        "Present the progress and win support at home and abroad.",
                        &[Give(K::Prestige, 2), Give(K::Approval, 1)],
                    ),
                ];
                A
            }
        }
    }
}
impl World {
    fn change_text(&self, content: &Content, id: &CountryId, c: &LabChange) -> String {
        match c {
            Work(v) if *v < 0 => format!("−{}% of the work", -v),
            Work(v) => format!("+{v}% of the work"),
            Delay(v) if *v < 0 => format!("{} days earlier", -v),
            Delay(v) => format!("{v} days later"),
            Give(kind, amount) => self.effect_text(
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
                            .map(|c| self.change_text(content, id, c))
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                };
                format!("{chance}% chance: {}. Otherwise: {}", list(good), list(bad))
            }
        }
    }
}
impl MomentOption {
    /// What the answer does, in plain words, odds included.
    pub fn lines(&self, world: &World, content: &Content, id: &CountryId) -> Vec<String> {
        self.changes
            .iter()
            .map(|c| world.change_text(content, id, c))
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
        q.cash = Money(self.bps(content, actor, o.price()));
        q.lines = o.lines(self, content, actor);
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
            said.push(self.change_text(content, id, &c));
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
