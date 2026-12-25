//! Orders about wording, votes, enforcement and programmes: price, terms and effect.
use super::super::views::bps;
use super::views::{lower, total};
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LawOrder {
    /// Add a clause to the bill under way.
    Amend {
        clause: BillClause,
    },
    /// Vote down an opponents' amendment.
    StripAmendment,
    /// Buy the votes of one bench or council group for this bill.
    Deal {
        bench: BenchRef,
    },
    /// Halve the time between decisions.
    Urgent,
    /// End a talking-out.
    Closure,
    /// Tie the government's life to the next vote in the lower house.
    Confidence,
    /// A push to make the law in one field stick.
    Enforce {
        category: LawCategory,
    },
    /// Remove the end date of a law about to lapse.
    Renew {
        category: LawCategory,
    },
    AnswerChallenge {
        answer: ChallengeAnswer,
    },
    /// `None` gives up the programme under way.
    Programme {
        programme: Option<LawProgramme>,
    },
    AnswerSideBill {
        answer: SideAnswer,
    },
}
impl World {
    fn open_text(&self, id: &CountryId) -> Result<&Bill, String> {
        let b = self
            .polity(id)
            .bill
            .as_ref()
            .ok_or("No bill is under way. Propose a law first.")?;
        if b.decree {
            return Err("The decree is already signed.".into());
        }
        if b.referendum.is_some() {
            return Err("The voters have the text now.".into());
        }
        Ok(b)
    }
    fn floor(&self, id: &CountryId) -> Result<(), String> {
        if self.polity(id).floor_time < 1 {
            return Err(if self.polity(id).regime.competitive() {
                "No floor time left. The house gives you one more slot every three months.".into()
            } else {
                "The council's calendar is full. A new slot opens every three months.".into()
            });
        }
        Ok(())
    }
    pub(super) fn law_order_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &LawOrder,
    ) -> Result<Quote, String> {
        let p = self.polity(id);
        let elected = p.regime.competitive();
        let mut q = Quote::default();
        let cash = |amount: i32| Money(bps(content, id, amount).max(1));
        let slot = "Uses 1 slot of floor time".to_string();
        match order {
            LawOrder::Amend { clause } => {
                let b = self.open_text(id)?;
                if b.clauses.contains(clause) {
                    return Err("Already in the text.".into());
                }
                let own = b
                    .clauses
                    .iter()
                    .filter(|c| **c != BillClause::PoisonPill)
                    .count();
                if own >= MAX_CLAUSES {
                    return Err(format!("A bill carries {MAX_CLAUSES} clauses at most."));
                }
                if b.law.category() == LawCategory::Rule {
                    return Err("A constitution is written whole.".into());
                }
                match clause {
                    BillClause::Sunset => {
                        q.influence = 5;
                        q.lines = vec![
                            "Doubters find it easier to vote yes".into(),
                            "The old law returns after five years unless you renew it".into(),
                        ];
                    }
                    BillClause::Exempt(k) => {
                        let lean = self
                            .law_leanings(id, b.law)
                            .iter()
                            .find(|l| l.group == *k)
                            .map_or(0, |l| l.lean);
                        if lean >= 0 {
                            return Err("They have nothing to be exempted from.".into());
                        }
                        if b.clauses.iter().any(|c| matches!(c, BillClause::Exempt(_))) {
                            return Err("One exemption is a compromise. Two are a hole.".into());
                        }
                        q.influence = 10;
                        q.lines = vec![
                            format!("{} stop fighting this bill", self.group_name(id, *k)),
                            "Enforcement settles 12% lower".into(),
                            "−4 approval from civic movements for a year".into(),
                        ];
                    }
                    BillClause::Enforced => {
                        q.influence = 5;
                        q.cash = cash(4);
                        q.lines = vec![
                            "Enforcement settles 15% higher and grows faster".into(),
                            "Opponents fight harder".into(),
                        ];
                    }
                    BillClause::Phased => {
                        q.influence = 5;
                        q.lines = vec![
                            "Every bench is a little calmer".into(),
                            "The law takes hold half as fast".into(),
                        ];
                    }
                    BillClause::PoisonPill | BillClause::Executive | BillClause::Narrowed => {
                        return Err("Only others can put that in the text.".into());
                    }
                }
                self.quote_shift(id, b, &mut q, |b| b.clauses.push(*clause));
            }
            LawOrder::StripAmendment => {
                let b = self.open_text(id)?;
                if !b.clauses.contains(&BillClause::PoisonPill) {
                    return Err("There is no hostile amendment in the text.".into());
                }
                q.influence = 12;
                q.lines = vec![
                    "The wrecking amendment is voted out".into(),
                    "−6 momentum for the bill".into(),
                ];
            }
            LawOrder::Deal { bench } => {
                let b = self.open_text(id)?;
                if b.deals.contains(bench) {
                    return Err("They have already named their price.".into());
                }
                if b.deals.len() >= 3 {
                    return Err(
                        "Three deals on one bill. The rest of the house has noticed.".into(),
                    );
                }
                let counts: Vec<HeadCount> = self
                    .bill_route(id, b)
                    .iter()
                    .skip(usize::from(b.phase))
                    .filter_map(|s| self.head_count(id, b, s))
                    .collect();
                let seat = counts
                    .iter()
                    .flat_map(|c| c.benches.iter().map(move |x| (x, c.seats)))
                    .filter(|(x, _)| x.bench == *bench)
                    .max_by_key(|(x, seats)| x.seats * 1000 / seats)
                    .ok_or("They have no vote left to give on this bill.")?;
                let share = seat.0.seats * 100 / seat.1.max(1);
                if seat.0.stance >= 60 {
                    return Err("They are with you already.".into());
                }
                q.influence = 8 + share / 4;
                q.cash = cash(1 + share / 20);
                q.lines = vec![
                    "+45 to how they lean on this bill".into(),
                    "−1 legitimacy for 6 months".into(),
                ];
                self.quote_shift(id, b, &mut q, |b| b.deals.push(bench.clone()));
            }
            LawOrder::Urgent => {
                let b = self.open_text(id)?;
                if b.urgent {
                    return Err("Already on the fast track.".into());
                }
                if constitutional(b.law) && elected {
                    return Err("The rules of the game cannot be changed in a hurry.".into());
                }
                self.floor(id)?;
                q.influence = 6;
                q.lines = vec![
                    slot,
                    "Decisions come twice as fast".into(),
                    "Benches outside government lean 8 further away".into(),
                ];
            }
            LawOrder::Closure => {
                let b = self.open_text(id)?;
                if b.delaying == 0 {
                    return Err("Nobody is holding this bill up.".into());
                }
                self.floor(id)?;
                q.influence = 8;
                q.lines = vec![
                    slot,
                    if elected {
                        "Debate is cut off and the bill moves again".into()
                    } else {
                        "The files are found and the draft moves again".into()
                    },
                    "−2 legitimacy for 6 months".into(),
                ];
            }
            LawOrder::Confidence => {
                if !p.parliamentary() {
                    return Err(
                        "Only a government that answers to a chamber can risk its life there."
                            .into(),
                    );
                }
                let b = self.open_text(id)?;
                if b.confidence {
                    return Err("The stakes are already as high as they go.".into());
                }
                let stage = self.bill_stage(id, b);
                if stage.kind != StageKind::House || stage.house != 0 {
                    return Err("Wait until the bill is before the lower house.".into());
                }
                q.influence = 10;
                q.lines = vec![
                    "Your benches fall into line".into(),
                    "Win: +5 legitimacy for a year".into(),
                    "Lose: the bill dies, −12 legitimacy and early elections".into(),
                ];
                self.quote_shift(id, b, &mut q, |b| b.confidence = true);
            }
            LawOrder::Enforce { category } => {
                let r = p
                    .rollouts
                    .get(category)
                    .ok_or("This law was settled long before you. Everybody knows it.")?;
                let key = format!("enforce:{}", category.label());
                if let Some(day) = p.cooldowns.get(&key) {
                    return Err(format!(
                        "The inspectors have just been. Again from {}.",
                        spelled(*day)
                    ));
                }
                if r.level >= 95 {
                    return Err("It is obeyed almost everywhere.".into());
                }
                q.influence = 10;
                q.cash = cash(3);
                q.lines = vec![
                    format!(
                        "Enforcement rises from {}% to {}% at once",
                        r.level,
                        (r.level + 15).min(100)
                    ),
                    format!(
                        "It settles at {}% in the long run unless the reasons change",
                        self.enforcement_target(id, *category)
                    ),
                    "−3 approval from groups that lose by the law".into(),
                ];
            }
            LawOrder::Renew { category } => {
                let r = p
                    .rollouts
                    .get(category)
                    .ok_or("That law has no end date.")?;
                let until = r.until.ok_or("That law has no end date.")?;
                if until.units().saturating_sub(self.day.units()) > LAW_RENEWAL_DAYS {
                    return Err(format!(
                        "Too early. It can be renewed from {}.",
                        spelled(CampaignDay::new(until.units() - LAW_RENEWAL_DAYS))
                    ));
                }
                self.floor(id)?;
                q.influence = 12;
                q.lines = vec![slot, format!("{} becomes permanent", r.law.label())];
            }
            LawOrder::AnswerChallenge { answer } => {
                let c = p.challenge.as_ref().ok_or("Nobody is contesting a law.")?;
                let court = c.kind == ChallengeKind::Court;
                let odds = self.challenge_odds(id);
                match answer {
                    ChallengeAnswer::Defend => {
                        if c.defended {
                            return Err("Your best people are already on it.".into());
                        }
                        q.influence = 12;
                        q.lines = vec![format!(
                            "Chance that the law survives rises from {odds}% to {}%",
                            (odds + 20).min(95)
                        )];
                        if !court {
                            q.lines.push("−4 loyalty for a year".into());
                        }
                    }
                    ChallengeAnswer::Settle => {
                        q.cash = cash(3);
                        q.lines = vec![
                            format!("{} drop their objections", self.group_name(id, c.leader)),
                            "They are exempt: enforcement settles 12% lower".into(),
                        ];
                    }
                }
            }
            LawOrder::Programme { programme: None } => {
                p.programme.ok_or("No programme is under way.")?;
                q.lines = vec!["−4 legitimacy for a year".into()];
            }
            LawOrder::Programme {
                programme: Some(programme),
            } => {
                if p.programme.is_some() {
                    return Err("One programme at a time. Finish or drop the current one.".into());
                }
                p.programme_open(*programme)?;
                let left = p.programme_left(*programme);
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "Laws still to pass: {}",
                        left.iter()
                            .map(|l| l.label())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    "+6 to the chances of each of its laws in drafting and committee".into(),
                    "Finished when every law stands and is obeyed in 40% of the country".into(),
                ];
                for (kind, amount) in programme.definition().bonus {
                    let effect = Effect {
                        kind: *kind,
                        amount: *amount,
                        days: None,
                        target: None,
                    };
                    q.lines
                        .push(format!("Then: {}", effect_text(content, id, &effect)));
                }
            }
            LawOrder::AnswerSideBill { answer } => {
                let s = p
                    .side_bill
                    .as_ref()
                    .ok_or("No outside bill is on the table.")?;
                let who = self.group_name(id, s.sponsor);
                match answer {
                    SideAnswer::GiveTime => {
                        if s.passed {
                            return Err("It has already passed.".into());
                        }
                        if let Some(b) = &p.bill {
                            return Err(format!(
                                "{} is under way. Finish or withdraw it first.",
                                b.law.label()
                            ));
                        }
                        self.floor(id)?;
                        q.influence = 5;
                        q.lines = vec![
                            slot,
                            "It becomes your bill, already past drafting".into(),
                            format!("+6 approval for a year: {who}"),
                        ];
                    }
                    SideAnswer::Block => {
                        if s.passed {
                            return Err("It has already passed.".into());
                        }
                        self.floor(id)?;
                        q.influence = 5;
                        q.lines = vec![
                            slot,
                            "The bill never reaches a vote".into(),
                            format!("−6 approval for a year: {who}"),
                            "−2 legitimacy for 6 months".into(),
                        ];
                    }
                    SideAnswer::Veto => {
                        if !p.executive_orders() {
                            return Err("Nobody here has a veto. Deny it time instead.".into());
                        }
                        if !s.passed {
                            return Err("There is nothing to veto until it passes.".into());
                        }
                        q.influence = 10;
                        q.lines = if s.share >= 67 {
                            vec![
                                format!("It won {}% of the vote: enough to override you", s.share),
                                "−4 legitimacy, and the law passes anyway".into(),
                            ]
                        } else {
                            vec![
                                format!(
                                    "It won {}% of the vote, short of the two thirds needed to override",
                                    s.share
                                ),
                                format!("The bill dies. −8 approval for a year: {who}"),
                            ]
                        };
                    }
                }
            }
        }
        Ok(q)
    }
    /// Tell the player what a change to the bill does to its odds.
    fn quote_shift(&self, id: &CountryId, b: &Bill, q: &mut Quote, change: impl FnOnce(&mut Bill)) {
        let mut next = b.clone();
        change(&mut next);
        let stage = self.bill_stage(id, b);
        let (now, then) = (
            self.stage_odds(id, b, &stage).advance,
            self.stage_odds(id, &next, &stage).advance,
        );
        q.lines
            .insert(0, format!("{}: from {now}% to {then}%", stage.name));
        let ahead = self
            .bill_route(id, b)
            .into_iter()
            .skip(usize::from(b.phase) + 1)
            .filter(|s| s.kind == StageKind::House);
        for (i, s) in ahead.enumerate() {
            let (now, then) = (
                self.stage_odds(id, b, &s).advance,
                self.stage_odds(id, &next, &s).advance,
            );
            q.lines
                .insert(1 + i, format!("{}: from {now}% to {then}%", s.name));
        }
    }
    pub(super) fn law_order_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &LawOrder,
    ) -> Result<String, String> {
        use MemoryTopic as Topic;
        let day = self.day;
        let elected = self.polity(id).regime.competitive();
        let spends_time = matches!(
            order,
            LawOrder::Urgent
                | LawOrder::Closure
                | LawOrder::Renew { .. }
                | LawOrder::AnswerSideBill {
                    answer: SideAnswer::GiveTime | SideAnswer::Block
                }
        );
        if spends_time {
            self.polity_mut(id).floor_time -= 1;
        }
        Ok(match order {
            LawOrder::Amend { clause } => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.clauses.push(*clause);
                b.clauses.sort_unstable();
                let title = lower(b.law.label());
                if matches!(clause, BillClause::Exempt(_)) {
                    self.group_remember(
                        id,
                        Topic::Group(GroupKind::Civic),
                        -4,
                        365,
                        "Special treatment",
                    );
                }
                format!("Added to {title}: {}.", lower(clause.label()))
            }
            LawOrder::StripAmendment => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.clauses.retain(|c| *c != BillClause::PoisonPill);
                b.momentum = (b.momentum - 6).max(-60);
                format!(
                    "The wrecking amendment to {} is voted out.",
                    lower(b.law.label())
                )
            }
            LawOrder::Deal { bench } => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.deals.push(bench.clone());
                b.deals.sort_unstable();
                let title = lower(b.law.label());
                self.group_remember(id, Topic::Legitimacy, -1, 180, "Votes for favours");
                format!(
                    "A deal on {title}: {}.",
                    self.bench_name(content, id, bench)
                )
            }
            LawOrder::Urgent => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.urgent = true;
                let left = b.next_review.units() - day.units();
                b.next_review = CampaignDay::new(day.units() + (left / 2).max(1));
                format!("{} goes on the fast track.", b.law.label())
            }
            LawOrder::Closure => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.delaying = 0;
                let title = lower(b.law.label());
                self.group_remember(id, Topic::Legitimacy, -2, 180, "Debate cut short");
                if elected {
                    format!("Debate on {title} is cut off.")
                } else {
                    format!("The missing files on {title} turn up on the right desk.")
                }
            }
            LawOrder::Confidence => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.confidence = true;
                format!("{} becomes a matter of confidence.", b.law.label())
            }
            LawOrder::Enforce { category } => {
                let r = self
                    .polity_mut(id)
                    .rollouts
                    .get_mut(category)
                    .ok_or("No law")?;
                r.level = (r.level + 15).min(100);
                let (law, old) = (r.law, r.old);
                for k in GroupKind::ALL {
                    if self.law_gain(id, *k, law, old) < 0 {
                        self.group_remember(
                            id,
                            Topic::Group(*k),
                            -3,
                            270,
                            "Inspectors at the door",
                        );
                    }
                }
                self.set_politics_cooldown(id, format!("enforce:{}", category.label()), 365);
                format!("Inspectors go out to enforce {}.", lower(law.label()))
            }
            LawOrder::Renew { category } => {
                let r = self
                    .polity_mut(id)
                    .rollouts
                    .get_mut(category)
                    .ok_or("No law")?;
                r.until = None;
                r.clauses.retain(|c| *c != BillClause::Sunset);
                format!("{} is made permanent.", r.law.label())
            }
            LawOrder::AnswerChallenge { answer } => {
                let c = self.polity(id).challenge.clone().ok_or("No challenge")?;
                let title = lower(c.law.label());
                if *answer == ChallengeAnswer::Defend {
                    if let Some(c) = &mut self.polity_mut(id).challenge {
                        c.defended = true;
                    }
                    if c.kind == ChallengeKind::Court {
                        format!("The best lawyers in the ministry take on {title}.")
                    } else {
                        self.group_remember(id, Topic::Loyalty, -4, 365, "Leaned on");
                        format!("The leader makes some telephone calls about {title}.")
                    }
                } else {
                    let p = self.polity_mut(id);
                    p.challenge = None;
                    if let Some(r) = p.rollouts.get_mut(&c.law.category()) {
                        r.clauses.push(BillClause::Exempt(c.leader));
                        r.clauses.sort_unstable();
                        r.clauses.dedup();
                    }
                    format!("The case against {title} is settled out of sight.")
                }
            }
            LawOrder::Programme { programme } => {
                let old = std::mem::replace(&mut self.polity_mut(id).programme, *programme);
                match (programme, old) {
                    (Some(k), _) => {
                        format!("The government sets out its programme: {}.", k.label())
                    }
                    (None, old) => {
                        self.group_remember(id, Topic::Legitimacy, -4, 365, "A programme dropped");
                        format!(
                            "The programme is dropped: {}.",
                            old.map_or("", LawProgramme::label)
                        )
                    }
                }
            }
            LawOrder::AnswerSideBill { answer } => {
                let s = self.polity(id).side_bill.clone().ok_or("No side bill")?;
                let title = lower(s.law.label());
                match answer {
                    SideAnswer::GiveTime => {
                        self.drop_side_bill(id);
                        let next = CampaignDay::new(day.units() + self.review_days(id));
                        let mut b = Bill::new(s.law, day, next);
                        b.phase = 1;
                        b.conceded = true;
                        b.momentum = 10;
                        self.polity_mut(id).bill = Some(b);
                        self.group_remember(
                            id,
                            Topic::Group(s.sponsor),
                            6,
                            365,
                            "They took up our bill",
                        );
                        format!("The government adopts the outsiders' bill: {title}.")
                    }
                    SideAnswer::Block => {
                        self.drop_side_bill(id);
                        self.group_remember(
                            id,
                            Topic::Group(s.sponsor),
                            -6,
                            365,
                            "Our bill was buried",
                        );
                        self.group_remember(id, Topic::Legitimacy, -2, 180, "A bill buried");
                        format!("No time is found for the outsiders' bill: {title}.")
                    }
                    SideAnswer::Veto if s.share >= 67 => {
                        self.group_remember(id, Topic::Legitimacy, -4, 365, "Veto overridden");
                        let today = self.day;
                        if let Some(s) = &mut self.polity_mut(id).side_bill {
                            s.next = CampaignDay::new(today.units() + 1);
                        }
                        format!("The veto of {title} is overridden by two thirds.")
                    }
                    SideAnswer::Veto => {
                        self.drop_side_bill(id);
                        self.group_remember(
                            id,
                            Topic::Group(s.sponsor),
                            -8,
                            365,
                            "Our law was vetoed",
                        );
                        format!("The president vetoes {title}.")
                    }
                }
            }
        })
    }
    /// Percent chance and reasons for a national vote, clamped the way it is rolled.
    pub fn referendum_odds(&self, id: &CountryId, law: Statute) -> i32 {
        total(&self.referendum_reasons(id, law)).clamp(10, 90)
    }
}
