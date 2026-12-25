//! Bills: reviews, referendums, passage and failure.
use super::engine::law_key;
use super::views::{lower, total};
use super::*;

impl World {
    pub(super) fn review_bill(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let Some(bill) = self.polity(id).bill.clone() else {
            return;
        };
        if bill.referendum.is_some_and(|d| d <= day) {
            self.count_referendum(content, id, &bill);
            return;
        }
        if bill.next_review > day {
            return;
        }
        if bill.decree {
            self.polity_mut(id).bill = None;
            self.enact(content, id, &bill);
            return;
        }
        let stage = self.bill_stage(id, &bill);
        if !matches!(stage.kind, StageKind::Drafting | StageKind::Committee) {
            self.decide_stage(content, id, &bill);
            return;
        }
        if bill.delaying > 0 {
            let next = CampaignDay::new(day.units() + self.stage_days(&bill, &stage));
            let b = self.polity_mut(id).bill.as_mut().expect("bill under way");
            b.delaying -= 1;
            b.next_review = next;
            b.pushed = false;
            let text = format!("{} is held up by delaying tactics.", bill.law.label());
            self.record_politics(id, false, text);
            return;
        }
        let odds = self.bill_odds(id).expect("bill under way");
        let roll = self.roll(&format!("bill:{}", id.0), 100);
        let outcome = if roll < odds.advance {
            BillOutcome::Advanced
        } else if roll < odds.advance + odds.stall {
            BillOutcome::Stalled
        } else {
            BillOutcome::Debated
        };
        let next = CampaignDay::new(day.units() + self.stage_days(&bill, &stage));
        let title = bill.law.label();
        let p = self.polity_mut(id);
        let b = p.bill.as_mut().expect("bill under way");
        b.reviews.push(BillReview {
            day,
            phase: b.phase,
            outcome,
        });
        if b.reviews.len() > 64 {
            b.reviews.remove(0);
        }
        b.next_review = next;
        b.pushed = false;
        let text;
        match outcome {
            BillOutcome::Advanced => {
                self.advance_bill(
                    content,
                    id,
                    format!("{title} leaves {}.", lower(&stage.name)),
                );
                self.harass_bill(id);
                return;
            }
            BillOutcome::Debated => {
                b.momentum = (b.momentum + 8).min(80);
                text = format!("{title}: the debate drags on, and gains ground.");
            }
            BillOutcome::Stalled => {
                b.stalls += 1;
                b.momentum = (b.momentum - 4).max(-60);
                text = format!("{title} stalls ({} of {MAX_STALLS}).", b.stalls);
                if b.stalls >= MAX_STALLS {
                    self.fail_bill(
                        id,
                        &format!("{title} fails. Its opponents delayed it until time ran out."),
                    );
                    return;
                }
            }
        }
        self.record_politics(id, false, text);
        self.harass_bill(id);
    }
    pub(super) fn count_referendum(&mut self, content: &Content, id: &CountryId, bill: &Bill) {
        let chance = total(&self.referendum_reasons(id, bill.law)).clamp(10, 90);
        let won = self.roll(&format!("referendum:{}", id.0), 100) < chance;
        let title = bill.law.label();
        let place = super::super::views::name(content, id);
        self.world_politics(
            id,
            &format!(
                "Voters in {place} {} {}.",
                if won { "approve" } else { "reject" },
                lower(title)
            ),
        );
        if won {
            self.polity_mut(id).bill = None;
            self.group_remember(id, MemoryTopic::Legitimacy, 8, 540, "Referendum won");
            self.record_politics(id, true, format!("The country votes yes: {title}."));
            self.enact(content, id, bill);
        } else {
            self.group_remember(id, MemoryTopic::Legitimacy, -10, 540, "Referendum lost");
            self.fail_bill(id, &format!("The country votes no: {title} is dead."));
        }
    }
    /// Close the bill under way without a law.
    pub(super) fn fail_bill(&mut self, id: &CountryId, text: &str) {
        let Some(bill) = self.polity_mut(id).bill.take() else {
            return;
        };
        for l in self.law_leanings(id, bill.law) {
            if l.lean >= 2 {
                self.group_remember(
                    id,
                    MemoryTopic::Group(l.group),
                    -4,
                    240,
                    &format!("Lost: {}", bill.law.label()),
                );
            }
        }
        self.set_politics_cooldown(id, law_key(bill.law.category()), FAILED_LAW_REST_DAYS);
        self.prune_movements(id);
        self.record_politics(id, true, text.into());
    }
    pub(super) fn enact(&mut self, content: &Content, id: &CountryId, bill: &Bill) {
        let (law, category) = (bill.law, bill.law.category());
        let place = super::super::views::name(content, id);
        let leader = self.law_champion(id, law);
        if let Some(target) = law.regime() {
            let since = self.day;
            self.polity_mut(id).transition = Some(Transition {
                target,
                cause: TransitionCause::Settlement,
                leader,
                since,
            });
            self.set_politics_cooldown(id, law_key(category), LAW_REST_DAYS);
            self.record_politics(
                id,
                true,
                format!(
                    "{} is agreed. The constitution changes hands next.",
                    law.label()
                ),
            );
            self.world_politics(
                id,
                &format!("{place} agrees to adopt {}.", lower(law.label())),
            );
            return;
        }
        for l in self.law_leanings(id, law) {
            // Losing a law you fought for is remembered longer than winning one.
            if l.lean <= -2 && !bill.clauses.contains(&BillClause::Exempt(l.group)) {
                let old = self.polity(id).law(category);
                self.group_remember(
                    id,
                    MemoryTopic::Group(l.group),
                    -3,
                    1095,
                    &format!("Taken away: {}", old.label()),
                );
            }
            if l.lean != 0 {
                let harsh = if bill.decree
                    && !bill.clauses.contains(&BillClause::Executive)
                    && l.lean < 0
                {
                    2
                } else {
                    1
                };
                self.group_remember(
                    id,
                    MemoryTopic::Group(l.group),
                    3 * l.lean * harsh,
                    365,
                    &format!("Passed: {}", law.label()),
                );
            }
        }
        let executive = bill.clauses.contains(&BillClause::Executive);
        if executive {
            self.group_remember(id, MemoryTopic::Legitimacy, -4, 365, "Rule by order");
        } else if bill.decree {
            self.group_remember(id, MemoryTopic::Legitimacy, -9, 540, "Rule by decree");
            self.group_remember(id, MemoryTopic::Unrest, 8, 240, "Rule by decree");
        } else {
            self.group_remember(id, MemoryTopic::Legitimacy, 3, 365, "A law delivered");
        }
        let until = CampaignDay::new(self.day.units() + 540);
        let old = Some(self.polity(id).law(category));
        // Opponents are counted against the law that is about to go.
        let risk = self.challenge_risk(id, law, bill.decree);
        self.install_law(id, law, bill.clauses.clone());
        let p = self.polity_mut(id);
        p.phasing.remove(&category);
        if bill.compromise {
            p.phasing.insert(category, until);
        }
        // Whoever fought to keep the old law now wants it back.
        for m in &mut p.movements {
            if m.defending && Some(m.law) == old {
                m.defending = false;
                m.radicalism = (m.radicalism + 12).min(100);
            }
        }
        let grateful: Vec<GroupKind> = p
            .movements
            .iter()
            .filter(|m| !m.defending && m.law == law)
            .map(|m| m.leader)
            .collect();
        for k in grateful {
            self.group_remember(id, MemoryTopic::Group(k), 10, 540, "Our demand was met");
            self.group_remember(id, MemoryTopic::Unrest, -6, 365, "Demands met");
        }
        self.set_politics_cooldown(id, law_key(category), LAW_REST_DAYS);
        self.start_challenge(id, bill, risk);
        self.prune_movements(id);
        self.refresh_effects(content, id);
        self.record_politics(id, true, format!("New law: {}.", law.label()));
        if matches!(
            category,
            LawCategory::Ballot
                | LawCategory::Speech
                | LawCategory::Economy
                | LawCategory::Welfare
                | LawCategory::Policing
                | LawCategory::Courts
                | LawCategory::Family
                | LawCategory::Privacy
        ) {
            self.world_politics(id, &format!("{place} adopts {}.", lower(law.label())));
        }
    }
    /// The largest group that gains from a law.
    pub(super) fn law_champion(&self, id: &CountryId, law: Statute) -> GroupKind {
        self.law_leanings(id, law)
            .iter()
            .max_by_key(|l| (l.lean.max(0) * l.clout, std::cmp::Reverse(l.group)))
            .map_or(GroupKind::Civic, |l| l.group)
    }
    pub(in crate::strategy) fn set_politics_cooldown(
        &mut self,
        id: &CountryId,
        key: String,
        days: u32,
    ) {
        let until = CampaignDay::new(self.day.units() + days);
        self.polity_mut(id).cooldowns.insert(key, until);
    }
}
