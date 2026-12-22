//! Daily, weekly and monthly movement of domestic politics.
use super::views::{lower, total};
use super::*;
use crate::developer::CommandOrigin;

/// Approval points per step of like or dislike for a law in force.
pub(super) const LAW_WEIGHT: i32 = 2;
const LAW_SOURCE: &str = "Changes to the law";
const GROUP_SOURCE: &str = "Interest groups";
const LEGITIMACY_SOURCE: &str = "Legitimacy";
const UNREST_SOURCE: &str = "Political unrest";
/// Every lasting effect politics can touch.
const KINDS: [EffectKind; 7] = [
    EffectKind::Income,
    EffectKind::PublicMood,
    EffectKind::InfluenceGain,
    EffectKind::Combat,
    EffectKind::Procurement,
    EffectKind::EnvoyEffect,
    EffectKind::Covert,
];

pub(super) fn new_leader(
    id: &CountryId,
    kind: GroupKind,
    serial: u64,
    day: CampaignDay,
) -> GroupLeader {
    let o = opening(id);
    let h = crate::stable_hash(format!("leader:{}:{}:{serial}", id.0, kind.label()).as_bytes());
    let h = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let pick = |shift: u32, n: usize| ((h >> shift) % n as u64) as usize;
    let (given, family) = (o.given[pick(40, 8)], o.family[pick(48, 8)]);
    let name = if matches!(id.0.as_str(), "CHN" | "JPN" | "PRK") {
        format!("{family} {given}")
    } else if id.0 == "MMR" {
        given.replace('-', " ") + " " + family.split('-').next().unwrap_or(family)
    } else {
        format!("{given} {family}")
    };
    GroupLeader {
        name,
        quality: GroupTrait::ALL[pick(56, GroupTrait::ALL.len())],
        since: day,
    }
}
pub(super) fn stage_for(unrest: i32, current: UnrestStage, upheaval: bool) -> UnrestStage {
    use UnrestStage::*;
    if upheaval {
        return Uprising;
    }
    let raw = |v: i32| match v {
        ..=19 => Calm,
        20..=39 => Protests,
        40..=59 => Strikes,
        _ => Crisis,
    };
    // A stage ends only once unrest is clearly below it.
    raw(unrest).max(raw(unrest + 4).min(current))
}
impl World {
    pub(in crate::strategy) fn politics_daily(&mut self, content: &Content, ids: &[CountryId]) {
        let weekly = self.day.units().is_multiple_of(7);
        for id in ids {
            self.sync_institutions(content, id);
            self.expire_politics(content, id);
            self.advance_transition(content, id);
            self.review_bill(content, id);
            if weekly {
                self.weekly_politics(content, id);
            }
            self.resolve_upheaval(content, id);
        }
    }
    pub(in crate::strategy) fn politics_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            self.shift_clout(content, id);
            self.shift_moods(id);
            self.review_movements(id);
            self.feed_institutions(id);
            self.political_incident(id);
            self.refresh_effects(content, id);
            let p = self.polity_mut(id);
            let (legitimacy, unrest) = (p.legitimacy, p.unrest);
            p.legitimacy_history.push(legitimacy);
            p.unrest_history.push(unrest);
            for list in [&mut p.legitimacy_history, &mut p.unrest_history] {
                if list.len() > HISTORY_MONTHS {
                    list.remove(0);
                }
            }
        }
    }
    /// Keep a line for the panel and tell the government itself.
    pub(super) fn record_politics(&mut self, id: &CountryId, important: bool, text: String) {
        let day = self.day;
        let p = self.polity_mut(id);
        p.records.push(PoliticalRecord {
            day,
            text: text.clone(),
        });
        if p.records.len() > RECORDS {
            p.records.remove(0);
        }
        let own = id == &self.player;
        self.event(id, important && own, text);
    }
    /// Leave a mark that fades on a known date, and feel it at once.
    pub(super) fn remember(
        &mut self,
        id: &CountryId,
        topic: MemoryTopic,
        amount: i32,
        days: u32,
        reason: &str,
    ) {
        let until = CampaignDay::new(self.day.units() + days);
        let p = self.polity_mut(id);
        let previous = p
            .memories
            .iter()
            .position(|m| m.topic == topic && m.reason == reason)
            .map_or(0, |i| p.memories.remove(i).amount);
        let felt = amount - previous;
        match topic {
            MemoryTopic::Group(k) => {
                let g = p.group_mut(k);
                g.mood = (g.mood + felt).clamp(0, 100);
            }
            MemoryTopic::Legitimacy => p.legitimacy = (p.legitimacy + felt).clamp(0, 100),
            MemoryTopic::Unrest => p.unrest = (p.unrest + felt / 2).clamp(0, 100),
            MemoryTopic::Loyalty => p.loyalty = (p.loyalty + felt).clamp(0, 100),
        }
        if amount == 0 {
            return;
        }
        if p.memories.len() >= MAX_MEMORIES {
            let oldest = (0..p.memories.len())
                .min_by_key(|i| p.memories[*i].until)
                .expect("memories");
            p.memories.remove(oldest);
        }
        p.memories.push(Memory {
            topic,
            amount,
            until,
            reason: reason.into(),
        });
    }
    /// Follow elections, leadership changes and constitutional changes made elsewhere.
    fn sync_institutions(&mut self, content: &Content, id: &CountryId) {
        let regime = self.governing_regime(content, id).expect("regime").clone();
        let number = self.countries[id].government_number;
        let polled = self.countries[id]
            .electoral_authority
            .as_ref()
            .and_then(|a| a.polls.last())
            .is_some_and(|poll| poll.day == self.day && poll.contested);
        let (old, seen) = {
            let p = self.polity(id);
            (p.regime.clone(), p.government)
        };
        if regime != old {
            self.conform_regime(content, id, regime);
        } else if number != seen {
            self.polity_mut(id).government = number;
            self.change_of_government(content, id);
        }
        if polled {
            self.remember(id, MemoryTopic::Legitimacy, 8, 540, "Fresh mandate");
        }
    }
    /// The governing groups that make the most of what a country has.
    pub(super) fn assemble(&self, id: &CountryId, seeds: &[GroupKind]) -> Vec<GroupKind> {
        let p = self.polity(id);
        let clout = p.clout();
        let mut chosen: Vec<GroupKind> = pillar(&p.regime).into_iter().collect();
        for s in seeds {
            if !chosen.contains(s) && chosen.len() < MAX_COALITION {
                chosen.push(*s);
            }
        }
        while chosen.len() < 4 {
            let best = GroupKind::ALL
                .iter()
                .filter(|k| !chosen.contains(k) && p.group(**k).mood >= 25)
                .map(|k| {
                    let bond: i32 = chosen.iter().map(|c| affinity(*c, *k)).sum();
                    let crowd = if chosen.len() >= 3 { 4 } else { 0 };
                    (clout[*k as usize] / 2 + bond - crowd, *k)
                })
                .max_by_key(|(v, k)| (*v, std::cmp::Reverse(*k)));
            match best {
                Some((v, k)) if v >= 5 || chosen.is_empty() => chosen.push(k),
                _ => break,
            }
        }
        if chosen.is_empty() {
            chosen.push(GroupKind::CivilService);
        }
        chosen.sort_unstable();
        chosen
    }
    fn change_of_government(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let elected = self.polity(id).regime.competitive();
        let place = super::super::views::name(content, id);
        if elected {
            let party = self.countries[id].ruling_party.clone();
            let coalition = self.assemble(id, party_bloc(&party.0));
            let title = content
                .country(id)
                .and_then(|d| d.parties.iter().find(|p| p.id == party))
                .map_or_else(|| "A new cabinet".to_string(), |p| p.name.clone());
            let p = self.polity_mut(id);
            p.coalition = coalition;
            p.office_since = day;
            p.next_reshuffle = day;
            p.bill = None;
            p.emergency_until = None;
            self.remember(id, MemoryTopic::Unrest, -10, 240, "A new government");
            self.record_politics(
                id,
                true,
                format!("{title} forms a government around new groups."),
            );
            self.world_politics(id, &format!("{title} takes office in {place}."));
        } else {
            let settled = self.polity(id).succession;
            let (legitimacy, unrest, loyalty) = if settled >= 60 {
                (-3, 0, 4)
            } else {
                (-14, 12, -12)
            };
            self.remember(
                id,
                MemoryTopic::Legitimacy,
                legitimacy,
                540,
                "Change at the top",
            );
            self.remember(id, MemoryTopic::Unrest, unrest, 240, "Contested succession");
            self.remember(id, MemoryTopic::Loyalty, loyalty, 365, "Change at the top");
            let p = self.polity_mut(id);
            p.succession = (settled - 15).max(20);
            p.office_since = day;
            self.record_politics(
                id,
                true,
                if settled >= 60 {
                    "New leadership takes over as planned. The succession holds.".into()
                } else {
                    "New leadership takes over and rivals dispute the succession.".into()
                },
            );
            self.world_politics(id, &format!("The leadership of {place} has changed hands."));
        }
    }
    /// News for the player about somebody else's politics.
    pub(super) fn world_politics(&mut self, id: &CountryId, text: &str) {
        if id != &self.player {
            let player = self.player.clone();
            self.event(&player, false, format!("World news: {text}"));
        }
    }
    /// Bring laws and government into line with a constitution that has just changed.
    fn conform_regime(&mut self, content: &Content, id: &CountryId, regime: Regime) {
        let day = self.day;
        let number = self.countries[id].government_number;
        let party = self.countries[id].ruling_party.clone();
        let transition = self.polity_mut(id).transition.take();
        let achieved = transition.as_ref().filter(|t| t.target == regime).cloned();
        {
            let p = self.polity_mut(id);
            p.regime = regime.clone();
            p.government = number;
            p.office_since = day;
            p.bill = None;
            p.upheaval = None;
            p.plot_since = None;
            p.emergency_until = None;
            p.next_reshuffle = day;
            p.phasing.clear();
            let elected = regime.competitive();
            for (category, law) in &mut p.laws {
                let next = match (category, *law) {
                    (LawCategory::Ballot, Statute::NoBallot | Statute::ApprovedLists)
                        if elected =>
                    {
                        Statute::OpenBallot
                    }
                    (LawCategory::Ballot, Statute::OpenBallot | Statute::ProportionalBallot)
                        if !elected =>
                    {
                        if regime == Regime::Theocracy || regime == Regime::SingleParty {
                            Statute::ApprovedLists
                        } else {
                            Statute::NoBallot
                        }
                    }
                    (LawCategory::Speech, Statute::StatePress) if elected => Statute::FreePress,
                    (LawCategory::Speech, Statute::FreePress | Statute::OpenRecords)
                        if !elected =>
                    {
                        Statute::LicensedPress
                    }
                    (LawCategory::Policing, Statute::SecretPolice) if elected => {
                        Statute::NationalPolice
                    }
                    (LawCategory::Army, Statute::PoliticalArmy) if elected => {
                        Statute::NationalService
                    }
                    (LawCategory::Labour, Statute::UnionsBanned | Statute::OfficialUnions)
                        if elected =>
                    {
                        Statute::FreeUnions
                    }
                    (_, same) => same,
                };
                *law = next;
            }
            p.stage = stage_for(p.unrest, p.stage, false);
        }
        let seeds: Vec<GroupKind> = match &achieved {
            Some(t) => vec![t.leader],
            None if regime.competitive() => party_bloc(&party.0).to_vec(),
            None => vec![],
        };
        let coalition = self.assemble(id, &seeds);
        self.polity_mut(id).coalition = coalition;
        // The older workflow charges every constitutional change the same shock. A
        // settlement the country asked for wins most of that back at once.
        let relief = match achieved.as_ref().map(|t| t.cause) {
            Some(TransitionCause::Settlement | TransitionCause::Revolution) => 16,
            Some(TransitionCause::Coup) => 5,
            None => 0,
        };
        self.shift_approval(id, relief);
        self.remember(id, MemoryTopic::Legitimacy, 10, 540, "A new beginning");
        self.remember(id, MemoryTopic::Unrest, -18, 540, "A new beginning");
        self.polity_mut(id).succession = 55;
        self.prune_movements(id);
        self.refresh_effects(content, id);
        let place = super::super::views::name(content, id);
        let label = lower(regime.label());
        self.record_politics(id, true, format!("The country now lives under {label}."));
        self.world_politics(id, &format!("{place} is now under {label}."));
    }
    fn expire_politics(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let p = self.polity_mut(id);
        p.memories.retain(|m| m.until > day);
        p.cooldowns.retain(|_, d| *d > day);
        let phased = p.phasing.len();
        p.phasing.retain(|_, d| *d > day);
        let phased = phased != p.phasing.len();
        let ended = p.emergency_until.take_if(|d| *d <= day).is_some();
        for m in &mut p.movements {
            m.talks_until.take_if(|d| *d <= day);
        }
        if phased {
            self.refresh_effects(content, id);
        }
        if ended {
            self.record_politics(id, true, "The state of emergency expires.".into());
        }
    }
    /// Carry an agreed or forced change of regime through the constitution.
    fn advance_transition(&mut self, content: &Content, id: &CountryId) {
        let Some(t) = self.polity(id).transition.clone() else {
            return;
        };
        let Some(state) = self.countries[id].constitution.as_ref() else {
            return;
        };
        if let Some(pending) = &state.pending {
            if pending.target != t.target && t.cause != TransitionCause::Settlement {
                let request = pending.id;
                self.order_constitution(content, id, Action::CancelConstitution { request });
            }
            return;
        }
        if self.day < state.next_request_day {
            return;
        }
        let contested = t.cause != TransitionCause::Settlement || self.countries[id].approval < 60;
        let Some(route) = content
            .constitutions
            .as_ref()
            .and_then(|r| r.route(contested).ok())
        else {
            return;
        };
        let cost = (gdp_of(content, id) * route.cost_bps.units_i64() / 10_000).max(1);
        let short = cost - self.countries[id].available_cash().0;
        let c = self.countries.get_mut(id).expect("country");
        // The groups that carried the change now sit where the older rules look for consent.
        c.elite_support = c.elite_support.max(92);
        c.legislative_support = c.legislative_support.max(80);
        c.council_support = c.council_support.max(92);
        if short > 0 {
            self.strategy_receive(id, short, "Emergency advance to the provisional government");
        }
        let action = Action::Reconstitute {
            target: t.target.clone(),
            contested,
        };
        if self
            .preview_constitution(content, id, &t.target, contested)
            .is_ok()
        {
            self.order_constitution(content, id, action);
        }
    }
    fn order_constitution(&mut self, content: &Content, id: &CountryId, action: Action) {
        let command = self.command(id.clone(), action);
        if let Err(reason) = self.apply_checked(content, command, CommandOrigin::Ai) {
            self.event_error.get_or_insert(reason);
        }
    }

    // ---- Bills -----------------------------------------------------------------

    fn review_bill(&mut self, content: &Content, id: &CountryId) {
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
        let odds = self.bill_odds(id).expect("bill under way");
        let roll = self.roll(&format!("bill:{}", id.0), 100);
        let outcome = if roll < odds.advance {
            BillOutcome::Advanced
        } else if roll < odds.advance + odds.stall {
            BillOutcome::Stalled
        } else {
            BillOutcome::Debated
        };
        let phases = self.bill_phases(id, &bill).len();
        let next = CampaignDay::new(day.units() + self.review_days(id));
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
        let mut text = None;
        match outcome {
            BillOutcome::Advanced => {
                b.phase += 1;
                b.momentum /= 2;
                if usize::from(b.phase) >= phases {
                    p.bill = None;
                    self.enact(content, id, &bill);
                    return;
                }
            }
            BillOutcome::Debated => {
                b.momentum = (b.momentum + 8).min(80);
                text = Some(format!("{title}: the debate drags on, and gains ground."));
            }
            BillOutcome::Stalled => {
                b.stalls += 1;
                b.momentum = (b.momentum - 4).max(-60);
                text = Some(format!("{title} stalls ({} of {MAX_STALLS}).", b.stalls));
                if b.stalls >= MAX_STALLS {
                    self.fail_bill(id, &format!("{title} is dead. Its opponents outlasted it."));
                    return;
                }
            }
        }
        let b = self.polity(id).bill.as_ref().expect("bill under way");
        let phase = self.bill_phases(id, b)[usize::from(b.phase)];
        let text = text.unwrap_or_else(|| format!("{title} moves on: {}.", lower(phase)));
        self.record_politics(id, false, text);
    }
    fn count_referendum(&mut self, content: &Content, id: &CountryId, bill: &Bill) {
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
            self.remember(id, MemoryTopic::Legitimacy, 8, 540, "Referendum won");
            self.record_politics(id, true, format!("The country votes yes: {title}."));
            self.enact(content, id, bill);
        } else {
            self.remember(id, MemoryTopic::Legitimacy, -10, 540, "Referendum lost");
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
                self.remember(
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
    fn enact(&mut self, content: &Content, id: &CountryId, bill: &Bill) {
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
            if l.lean != 0 {
                let harsh = if bill.decree && l.lean < 0 { 2 } else { 1 };
                self.remember(
                    id,
                    MemoryTopic::Group(l.group),
                    3 * l.lean * harsh,
                    365,
                    &format!("Passed: {}", law.label()),
                );
            }
        }
        if bill.decree {
            self.remember(id, MemoryTopic::Legitimacy, -9, 540, "Rule by decree");
            self.remember(id, MemoryTopic::Unrest, 8, 240, "Rule by decree");
        } else {
            self.remember(id, MemoryTopic::Legitimacy, 3, 365, "A law delivered");
        }
        let until = CampaignDay::new(self.day.units() + 540);
        let p = self.polity_mut(id);
        let old = p.laws.insert(category, law);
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
            self.remember(id, MemoryTopic::Group(k), 10, 540, "Our demand was met");
            self.remember(id, MemoryTopic::Unrest, -6, 365, "Demands met");
        }
        self.set_politics_cooldown(id, law_key(category), LAW_REST_DAYS);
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
        ) {
            self.world_politics(id, &format!("{place} adopts {}.", lower(law.label())));
        }
    }
    /// The largest group that gains from a law.
    fn law_champion(&self, id: &CountryId, law: Statute) -> GroupKind {
        self.law_leanings(id, law)
            .iter()
            .max_by_key(|l| (l.lean.max(0) * l.clout, std::cmp::Reverse(l.group)))
            .map_or(GroupKind::Civic, |l| l.group)
    }
    pub(super) fn set_politics_cooldown(&mut self, id: &CountryId, key: String, days: u32) {
        let until = CampaignDay::new(self.day.units() + days);
        self.polity_mut(id).cooldowns.insert(key, until);
    }

    // ---- Groups ----------------------------------------------------------------

    fn shift_clout(&mut self, content: &Content, id: &CountryId) {
        let o = opening(id);
        let first = content.country(id).map_or(Statute::ParliamentaryRule, |d| {
            Statute::of_regime(&d.regime)
        });
        let mut change = [0; 8];
        let p = self.polity(id);
        for s in p.statutes() {
            for (k, v) in s.definition().clout {
                change[*k as usize] += v;
            }
        }
        for s in o.laws.iter().chain([&first]) {
            for (k, v) in s.definition().clout {
                change[*k as usize] -= v;
            }
        }
        let c = &self.countries[id];
        let n = self.nation(id);
        let of = |name: &str| {
            c.households
                .iter()
                .find(|h| h.id == name)
                .map_or(50, |h| h.approval)
        };
        change[GroupKind::Business as usize] += (of("owners") - 50) / 3;
        change[GroupKind::Labour as usize] += (50 - of("workers")).max(0) / 3;
        change[GroupKind::Farmers as usize] += (97 - c.report.food_coverage).clamp(0, 25);
        change[GroupKind::Security as usize] += n.exhaustion / 4
            + p.unrest / 4
            + match n.mobilisation {
                Mobilisation::Peacetime => 0,
                Mobilisation::Heightened => 8,
                Mobilisation::Mobilised => 18,
            };
        change[GroupKind::CivilService as usize] += (c.administration - 70) / 3;
        change[GroupKind::Faith as usize] += (48 - c.approval).max(0) / 3;
        change[GroupKind::Civic as usize] += p.unrest / 4;
        for g in &p.groups {
            change[g.kind as usize] += match g.leader.quality {
                GroupTrait::Organiser => 15,
                GroupTrait::Caretaker => -10,
                _ => 0,
            } + if p.governs(g.kind) { 6 } else { 0 };
        }
        for g in &mut self.polity_mut(id).groups {
            let i = g.kind as usize;
            let target = (o.power[i] * (100 + change[i]).clamp(25, 220) / 10).max(1);
            let gap = target - g.power;
            g.power = (g.power + gap / 10 + gap.signum()).max(1);
        }
    }
    fn shift_moods(&mut self, id: &CountryId) {
        for kind in GroupKind::ALL {
            let target = total(&self.group_reasons(id, *kind)).clamp(0, 100);
            let g = self.polity_mut(id).group_mut(*kind);
            let gap = target - g.mood;
            g.mood += gap.signum() * (gap.abs() / 4 + 1).min(gap.abs());
        }
        let loyalty = total(&self.loyalty_reasons(id)).clamp(0, 100);
        let month = self.day.units() / 30;
        let elected = self.polity(id).regime.competitive();
        let p = self.polity_mut(id);
        let gap = loyalty - p.loyalty;
        p.loyalty += gap.signum() * (gap.abs() / 4 + 1).min(gap.abs());
        if !elected && month.is_multiple_of(2) {
            p.succession = (p.succession - 1).max(15);
        }
        // Leaders retire, fall ill or lose a vote about once in eight years.
        let due: Vec<GroupKind> = GroupKind::ALL
            .iter()
            .copied()
            .filter(|k| {
                self.day.units() - self.polity(id).group(*k).leader.since.units() > 700
                    && self.roll(&format!("leader:{}:{}", id.0, k.label()), 72) == 0
            })
            .collect();
        for k in due {
            self.replace_leader(id, k, "takes over");
        }
    }
    pub(super) fn replace_leader(&mut self, id: &CountryId, kind: GroupKind, how: &str) {
        let day = self.day;
        let leader = new_leader(id, kind, u64::from(day.units()), day);
        let text = format!(
            "{} {how} as leader of {}: {}.",
            leader.name,
            self.group_name(id, kind),
            lower(leader.quality.label())
        );
        self.polity_mut(id).group_mut(kind).leader = leader;
        self.record_politics(id, false, text);
    }
    /// Legitimacy feeds the older institutions: chambers and elites follow authority.
    fn feed_institutions(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let elected = p.regime.competitive();
        let mut by = match p.legitimacy {
            ..=30 => -2,
            31..=40 => -1,
            70.. => 1,
            _ => 0,
        };
        if !elected && p.loyalty < 30 {
            by -= 1;
        }
        let c = self.countries.get_mut(id).expect("country");
        let backing = if elected {
            &mut c.legislative_support
        } else {
            &mut c.elite_support
        };
        // Authority helps a government up to a comfortable majority, not beyond it.
        if by < 0 || *backing < 70 {
            *backing = (*backing + by).clamp(0, 100);
        }
    }
    /// Publish the lasting effects of laws, groups, legitimacy and unrest.
    pub(super) fn refresh_effects(&mut self, _content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let clout = p.clout();
        let mut laws = [0; KINDS.len()];
        let mut groups = [0; KINDS.len()];
        let slot = |kind: EffectKind| {
            KINDS
                .iter()
                .position(|k| *k == kind)
                .expect("political effect")
        };
        for (category, s) in &p.laws {
            for (kind, v) in s.definition().effects {
                laws[slot(*kind)] += if p.phasing.contains_key(category) && *v > 0 {
                    v / 2
                } else {
                    *v
                };
            }
        }
        for s in &opening(id).laws {
            for (kind, v) in s.definition().effects {
                laws[slot(*kind)] -= v;
            }
        }
        for g in &p.groups {
            let (kind, each) = group_effect(g.kind);
            groups[slot(kind)] += each * group_weight(clout[g.kind as usize], g.mood);
        }
        let legitimacy = (p.legitimacy - 50) / 3;
        let stage = p.stage;
        let n = self.nation_mut(id);
        for (i, kind) in KINDS.iter().enumerate() {
            n.set_modifier(LAW_SOURCE, *kind, laws[i]);
            n.set_modifier(GROUP_SOURCE, *kind, groups[i]);
            let unrest = unrest_effects(stage)
                .iter()
                .find(|(k, _)| k == kind)
                .map_or(0, |(_, v)| *v);
            n.set_modifier(UNREST_SOURCE, *kind, unrest);
        }
        n.set_modifier(LEGITIMACY_SOURCE, EffectKind::InfluenceGain, legitimacy);
    }

    // ---- Movements ---------------------------------------------------------------

    /// How strongly the country wants a law it does not have, and who would lead.
    pub(super) fn law_demand(&self, id: &CountryId, law: Statute) -> (i32, GroupKind) {
        let p = self.polity(id);
        let mut sum = 0;
        let mut best = (0, GroupKind::Civic);
        for l in self.law_leanings(id, law) {
            let g = p.group(l.group);
            if l.lean <= 0 || g.leader.quality == GroupTrait::Caretaker {
                continue;
            }
            let heat = match g.mood {
                ..=34 => 2,
                35..=49 => 1,
                _ => continue,
            };
            let v = l.clout * l.lean * heat;
            sum += v;
            if v > best.0 {
                best = (v, l.group);
            }
        }
        // A watchful state keeps discontent off the streets for longer.
        ((sum / 3 - p.order().max(0) / 2).max(0), best.1)
    }
    fn review_movements(&mut self, id: &CountryId) {
        self.prune_movements(id);
        let approval = self.countries[id].approval;
        let p = self.polity(id);
        let bill = p.bill.as_ref().map(|b| b.law);
        let (legitimacy, order) = (p.legitimacy, p.order());
        let mut next = p.movements.clone();
        for m in &mut next {
            let current = p.law(m.law.category());
            let rival = bill.filter(|l| l.category() == m.law.category());
            let against = if m.defending {
                rival.unwrap_or(current)
            } else {
                current
            };
            let backers: i32 = GroupKind::ALL
                .iter()
                .filter(|k| m.law.stance(**k) > against.stance(**k))
                .map(|k| p.clout()[*k as usize] * (80 - p.group(*k).mood).clamp(10, 60) / 45)
                .sum();
            let target = (backers + (50 - approval).max(0) / 2).clamp(0, 90);
            m.support += (target - m.support).clamp(-6, 6);
            let leader = p.group(m.leader);
            let mut heat = 3 + (45 - legitimacy).max(0) / 8 - order / 8;
            if leader.leader.quality == GroupTrait::Firebrand {
                heat += 2;
            }
            if leader.mood >= 55 {
                heat -= 4;
            }
            if bill == Some(m.law) {
                heat -= 9;
            } else if m.talks_until.is_some() {
                heat -= 6;
            }
            m.radicalism = (m.radicalism + heat).clamp(0, 100);
        }
        let mut news = vec![];
        next.retain(|m| {
            let alive = m.support >= 7 && (m.radicalism > 0 || m.support >= 15);
            if !alive {
                news.push(format!(
                    "The movement fades away: {}.",
                    lower(&movement_title(m))
                ));
            }
            alive
        });
        self.polity_mut(id).movements = next;
        for text in news {
            self.record_politics(id, false, text);
        }
        self.start_movement(id);
    }
    fn start_movement(&mut self, id: &CountryId) {
        let p = self.polity(id);
        // Opponents of a bill organise first.
        if let Some(b) = p.bill.as_ref().filter(|b| !b.decree) {
            let current = p.law(b.law.category());
            let foes: Vec<GroupLeaning> = self
                .law_leanings(id, b.law)
                .into_iter()
                .filter(|l| l.lean < 0 && p.group(l.group).leader.quality != GroupTrait::Caretaker)
                .collect();
            let weight: i32 = foes.iter().map(|l| l.clout * -l.lean).sum::<i32>() / 2;
            let angry = foes
                .iter()
                .any(|l| l.lean <= -2 || p.group(l.group).mood < 40);
            if angry
                && weight >= 18
                && !p.movements.iter().any(|m| m.law == current)
                && p.movements.len() <= MAX_MOVEMENTS
                && self.roll(&format!("movement:against:{}", id.0), 100) < weight.min(45)
            {
                let leader = foes
                    .iter()
                    .max_by_key(|l| (l.clout * -l.lean, std::cmp::Reverse(l.group)))
                    .map_or(GroupKind::Civic, |l| l.group);
                self.add_movement(id, current, true, leader, weight.min(35));
                return;
            }
        }
        let p = self.polity(id);
        if p.movements.len() >= MAX_MOVEMENTS || p.transition.is_some() {
            return;
        }
        let shaky = p.legitimacy < 45;
        let mut best: Option<(i32, Statute, GroupKind)> = None;
        for d in &STATUTES {
            let category = d.category;
            if d.law == p.law(category)
                || p.movements.iter().any(|m| m.law.category() == category)
                || p.bill
                    .as_ref()
                    .is_some_and(|b| b.law.category() == category)
                || p.cooldowns.contains_key(&law_key(category))
                || d.law.suits(&p.regime).is_err()
                || p.regime.competitive() && d.law.repressive()
            {
                continue;
            }
            let (demand, leader) = self.law_demand(id, d.law);
            if category == LawCategory::Rule && (!shaky || p.group(leader).mood >= 30) {
                continue;
            }
            if best.is_none_or(|(v, _, _)| demand > v) {
                best = Some((demand, d.law, leader));
            }
        }
        if let Some((demand, law, leader)) = best
            && demand >= 12
            && self.roll(&format!("movement:for:{}", id.0), 100) < (demand / 2 + 4).min(30)
        {
            self.add_movement(id, law, false, leader, (demand / 2).clamp(12, 35));
        }
    }
    fn add_movement(
        &mut self,
        id: &CountryId,
        law: Statute,
        defending: bool,
        leader: GroupKind,
        support: i32,
    ) {
        let day = self.day;
        let movement = PopularMovement {
            id: self.st_mut().allocate(),
            law,
            defending,
            leader,
            support,
            radicalism: 15,
            started: day,
            talks_until: None,
            next_answer: day,
        };
        let text = format!(
            "A new movement led by {}: {}.",
            self.group_name(id, leader),
            lower(&movement_title(&movement))
        );
        self.polity_mut(id).movements.push(movement);
        self.record_politics(id, true, text);
    }
    /// Drop movements that got their way or lost their point.
    pub(super) fn prune_movements(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let bill = p.bill.as_ref().map(|b| b.law.category());
        let keep: Vec<bool> = p
            .movements
            .iter()
            .map(|m| {
                let category = m.law.category();
                let current = p.law(category);
                m.law.suits(&p.regime).is_ok()
                    && if m.defending {
                        current == m.law && bill == Some(category)
                    } else {
                        let coming = p.transition.as_ref().map(|t| Statute::of_regime(&t.target));
                        current != m.law && coming != Some(m.law)
                    }
            })
            .collect();
        let mut keep = keep.into_iter();
        self.polity_mut(id)
            .movements
            .retain(|_| keep.next().unwrap_or(true));
    }

    // ---- Legitimacy, unrest and upheaval ----------------------------------------

    fn weekly_politics(&mut self, content: &Content, id: &CountryId) {
        let step = |now: i32, target: i32| {
            let gap = target.clamp(0, 100) - now;
            gap.signum() * (1 + gap.abs() / 12).min(4).min(gap.abs())
        };
        let legitimacy = total(&self.legitimacy_reasons(id));
        let p = self.polity_mut(id);
        p.legitimacy += step(p.legitimacy, legitimacy);
        let unrest = total(&self.unrest_reasons(id));
        let day = self.day;
        let p = self.polity_mut(id);
        p.unrest += step(p.unrest, unrest);
        let before = p.stage;
        p.stage = stage_for(p.unrest, before, p.upheaval.is_some());
        let after = p.stage;
        if after >= UnrestStage::Crisis {
            p.crisis_since.get_or_insert(day);
        } else {
            p.crisis_since = None;
        }
        if before != after {
            self.refresh_effects(content, id);
            let place = super::super::views::name(content, id);
            let (text, news) = match after {
                UnrestStage::Calm => ("The streets are calm again.", None),
                UnrestStage::Protests if before > after => {
                    ("The strikes end. Marches go on.", None)
                }
                UnrestStage::Protests => ("Protests spread through the cities.", None),
                UnrestStage::Strikes if before > after => (
                    "The crisis eases, though strikes continue.",
                    Some("pulls back from the brink"),
                ),
                UnrestStage::Strikes => (
                    "Strikes close ports, schools and depots. Income suffers.",
                    None,
                ),
                _ => (
                    "National crisis. If this lasts, someone will try to bring the government down.",
                    Some("slides into a national crisis"),
                ),
            };
            self.record_politics(id, after != UnrestStage::Calm, text.into());
            if let Some(news) = news {
                self.world_politics(id, &format!("{place} {news}."));
            }
        }
        self.watch_officers(id);
        self.start_upheaval(content, id);
    }
    fn watch_officers(&mut self, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let share = p.clout()[GroupKind::Security as usize];
        let mood = p.group(GroupKind::Security).mood;
        let grip = if p.regime.competitive() {
            p.legitimacy
        } else {
            p.loyalty
        };
        let plotting = p.plot_since.is_some();
        let starts = share >= 12 && mood < 28 && grip < 35;
        let ends = share < 10 || mood >= 36 || grip >= 45;
        if !plotting && starts && p.rest_until <= day {
            self.polity_mut(id).plot_since = Some(day);
            self.record_politics(
                id,
                true,
                "Officers have begun to meet in private. Win back the security services or the ruling circle."
                    .into(),
            );
        } else if plotting && ends {
            self.polity_mut(id).plot_since = None;
            self.record_politics(
                id,
                true,
                "The plot dissolves. Nobody admits there was one.".into(),
            );
        }
    }
    fn start_upheaval(&mut self, content: &Content, id: &CountryId) {
        let Some((kind, 0)) = self.breaking_point(id) else {
            return;
        };
        let p = self.polity(id);
        if p.transition.is_some()
            || kind == UpheavalKind::Revolution && p.unrest < 68
            || self.roll(&format!("upheaval:{}", id.0), 100) >= 35
        {
            return;
        }
        let clout = p.clout();
        let leader = if kind == UpheavalKind::Coup {
            GroupKind::Security
        } else {
            p.movements
                .iter()
                .max_by_key(|m| (m.support * m.radicalism, std::cmp::Reverse(m.id)))
                .map(|m| m.leader)
                .filter(|k| !matches!(k, GroupKind::Security | GroupKind::CivilService))
                .unwrap_or_else(|| {
                    p.groups
                        .iter()
                        .filter(|g| {
                            !matches!(g.kind, GroupKind::Security | GroupKind::CivilService)
                        })
                        .max_by_key(|g| {
                            (
                                clout[g.kind as usize] * (100 - g.mood),
                                std::cmp::Reverse(g.kind),
                            )
                        })
                        .map_or(GroupKind::Civic, |g| g.kind)
                })
        };
        let day = self.day;
        let deadline = CampaignDay::new(day.units() + UPHEAVAL_DAYS);
        let p = self.polity_mut(id);
        p.upheaval = Some(Upheaval {
            kind,
            leader,
            started: day,
            deadline,
            answers: vec![],
        });
        p.stage = UnrestStage::Uprising;
        p.crisis_since.get_or_insert(day);
        self.refresh_effects(content, id);
        let who = self.group_name(id, leader);
        let place = super::super::views::name(content, id);
        let (text, news) = match kind {
            UpheavalKind::Coup => (
                format!("Tanks leave their barracks. Behind them: {who}."),
                format!("Troops move on the capital of {place}."),
            ),
            UpheavalKind::Revolution => (
                format!("The square is full and will not empty. At the front: {who}."),
                format!("Crowds besiege government buildings across {place}."),
            ),
        };
        self.record_politics(id, true, text);
        self.world_politics(id, &news);
    }
    fn resolve_upheaval(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let Some(u) = p.upheaval.clone() else {
            return;
        };
        let place = super::super::views::name(content, id);
        let defused = match u.kind {
            UpheavalKind::Revolution => p.unrest < 50,
            UpheavalKind::Coup => p.group(GroupKind::Security).mood >= 45,
        };
        if defused {
            self.end_upheaval(content, id);
            self.remember(id, MemoryTopic::Legitimacy, 4, 365, "Crisis defused");
            self.record_politics(
                id,
                true,
                "The standoff ends without a shot. Everyone goes home.".into(),
            );
            self.world_politics(id, &format!("The standoff in {place} ends peacefully."));
        } else if u.deadline <= self.day {
            let odds = self.upheaval_odds(id);
            if self.roll(&format!("upheaval:end:{}", id.0), 100) < odds {
                let hard = u.answers.contains(&UpheavalAnswer::Resist);
                self.end_upheaval(content, id);
                self.remember(id, MemoryTopic::Unrest, -30, 540, "The upheaval failed");
                self.remember(
                    id,
                    MemoryTopic::Legitimacy,
                    if hard { -6 } else { 5 },
                    540,
                    if hard {
                        "Blood in the square"
                    } else {
                        "The upheaval failed"
                    },
                );
                self.remember(
                    id,
                    MemoryTopic::Group(u.leader),
                    -12,
                    540,
                    "Defeated in the streets",
                );
                if hard {
                    self.world_opinion(id, -6);
                }
                let g = self.polity_mut(id).group_mut(u.leader);
                g.power = (g.power * 3 / 4).max(1);
                self.replace_leader(id, u.leader, "takes over");
                self.record_politics(
                    id,
                    true,
                    "The government survives. The reckoning starts.".into(),
                );
                self.world_politics(
                    id,
                    &format!(
                        "The government of {place} survives the {}.",
                        lower(u.kind.label())
                    ),
                );
            } else {
                self.fall(content, id, false);
            }
        }
    }
    fn end_upheaval(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let p = self.polity_mut(id);
        p.upheaval = None;
        p.plot_since = None;
        p.crisis_since = None;
        p.rest_until = CampaignDay::new(day.units() + UPHEAVAL_REST_DAYS);
        for m in &mut p.movements {
            m.radicalism /= 2;
        }
        p.stage = stage_for(p.unrest.min(59), UnrestStage::Calm, false);
        self.refresh_effects(content, id);
    }
    pub(super) fn world_opinion(&mut self, id: &CountryId, by: i32) {
        let others: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        for c in others {
            self.st_mut().shift_opinion(id, &c, by);
        }
    }
    /// The government loses. The country, and the campaign, go on.
    pub(super) fn fall(&mut self, content: &Content, id: &CountryId, yielded: bool) {
        let Some(u) = self.polity(id).upheaval.clone() else {
            return;
        };
        let target = self.upheaval_target(id);
        let place = super::super::views::name(content, id);
        self.end_upheaval(content, id);
        let harm = |kind: EffectKind, amount: i32| Effect {
            kind,
            amount,
            days: None,
            target: None,
        };
        let mut effects = vec![
            harm(EffectKind::Prestige, if yielded { -5 } else { -12 }),
            harm(EffectKind::Cash, if yielded { -10 } else { -35 }),
        ];
        if !yielded {
            effects.push(harm(EffectKind::Administration, -4));
            effects.push(harm(EffectKind::Readiness, -15));
            effects.push(harm(EffectKind::Army, -8));
        }
        self.apply_effects(content, id, &effects, "Fall of the government");
        self.remember(
            id,
            MemoryTopic::Unrest,
            -35,
            720,
            "The old government is gone",
        );
        self.remember(id, MemoryTopic::Group(u.leader), 20, 540, "Their side won");
        let since = self.day;
        let text = if let Some(target) = target {
            let label = lower(target.label());
            self.polity_mut(id).transition = Some(Transition {
                target,
                cause: match u.kind {
                    UpheavalKind::Coup => TransitionCause::Coup,
                    UpheavalKind::Revolution => TransitionCause::Revolution,
                },
                leader: u.leader,
                since,
            });
            self.prune_movements(id);
            format!("The government falls. A provisional council prepares {label}.")
        } else if self.polity(id).regime.competitive() {
            self.call_early_election(id);
            "The government falls and the country goes back to the polls.".into()
        } else {
            // The older rules replace leaders who have lost the elite.
            let c = self.countries.get_mut(id).expect("country");
            c.elite_support = c.elite_support.min(35);
            "The inner circle turns on the leader. A successor is being chosen.".into()
        };
        self.record_politics(id, true, text);
        self.world_politics(id, &format!("The government of {place} has fallen."));
    }
    fn call_early_election(&mut self, id: &CountryId) {
        let soon = CampaignDay::new(self.day.units() + 30);
        let c = self.countries.get_mut(id).expect("country");
        let announced = c
            .electoral_authority
            .as_ref()
            .is_some_and(|a| a.announced().is_some());
        if !announced && c.next_election.is_some_and(|d| d > soon) {
            c.next_election = Some(soon);
        }
    }
}
fn gdp_of(content: &Content, id: &CountryId) -> i64 {
    content.country(id).map_or(1, |d| d.gdp.units().max(1))
}
pub(super) fn law_key(category: LawCategory) -> String {
    format!("law:{}", category.label())
}
