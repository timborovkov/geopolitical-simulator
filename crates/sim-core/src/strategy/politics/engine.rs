//! Daily, weekly and monthly movement of domestic politics.
use super::laws_modern::opening_laws;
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
const KINDS: [EffectKind; 9] = [
    EffectKind::Income,
    EffectKind::PublicMood,
    EffectKind::InfluenceGain,
    EffectKind::Combat,
    EffectKind::Procurement,
    EffectKind::EnvoyEffect,
    EffectKind::Covert,
    EffectKind::Research,
    EffectKind::Production,
];

/// Label for a government formed in play. Grand-strategy campaigns name its
/// invented head; earlier rules keep their plain serial labels.
pub(crate) fn generated_government(
    content: &Content,
    id: &CountryId,
    kind: crate::ExecutiveBodyKind,
    government: crate::GovernmentId,
    plain: String,
) -> String {
    if content.strategy.is_none() {
        return plain;
    }
    let h = crate::stable_hash(format!("government:{}:{}", id.0, government.0).as_bytes());
    let h = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let who = full_name(
        id,
        opening(id).given[(h >> 40) as usize % 8],
        agitators::family_name(id, (h >> 48) as usize & 0xff),
    );
    let who = president_elect(id, government.0).map_or(who, str::to_owned);
    match kind {
        crate::ExecutiveBodyKind::Cabinet => format!("Cabinet of {who}"),
        crate::ExecutiveBodyKind::LeadershipCouncil => format!("Leadership of {who}"),
        crate::ExecutiveBodyKind::TransitionalAuthority => format!("Transitional rule of {who}"),
    }
}
/// A name for somebody who does not exist, in the style of the country.
pub(crate) fn invented_name(id: &CountryId, given: usize, family: usize) -> String {
    full_name(
        id,
        opening(id).given[given % 8],
        agitators::family_name(id, family),
    )
}
/// Family name first where that is the custom.
pub(super) fn full_name(id: &CountryId, given: &str, family: &str) -> String {
    if matches!(id.0.as_str(), "CHN" | "JPN" | "PRK") {
        format!("{family} {given}")
    } else if id.0 == "MMR" {
        given.replace('-', " ") + " " + family.split('-').next().unwrap_or(family)
    } else {
        format!("{given} {family}")
    }
}
pub(super) fn new_leader(
    id: &CountryId,
    kind: GroupKind,
    serial: u64,
    day: CampaignDay,
) -> GroupLeader {
    let h = crate::stable_hash(format!("leader:{}:{}:{serial}", id.0, kind.label()).as_bytes());
    let h = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let pick = |shift: u32, n: usize| ((h >> shift) % n as u64) as usize;
    // Each group draws different names, so no two opening leaders are namesakes.
    let shared = crate::stable_hash(format!("leaders:{}:{serial}", id.0).as_bytes());
    let given = opening(id).given[((shared >> 33) as usize % 8 + kind as usize) % 8];
    let family = agitators::family_name(id, (shared >> 45) as usize % 64 + 5 * kind as usize);
    let name = full_name(id, given, family);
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
            self.laws_daily(content, id);
            self.advance_transition(content, id);
            self.review_bill(content, id);
            if weekly {
                self.weekly_politics(content, id);
            }
            self.resolve_upheaval(content, id);
            self.elections_daily(content, id);
            if weekly && id != &self.player {
                self.party_ai_weekly(content, id);
            }
        }
    }
    pub(in crate::strategy) fn politics_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            self.shift_clout(content, id);
            self.shift_moods(id);
            self.review_movements(id);
            self.step_society(content, id);
            self.feed_institutions(id);
            self.political_incident(id);
            self.political_storm(content, id);
            self.laws_monthly(content, id);
            self.parties_monthly(content, id);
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
    pub(in crate::strategy) fn record_politics(
        &mut self,
        id: &CountryId,
        important: bool,
        text: String,
    ) {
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
    pub(in crate::strategy) fn group_remember(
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
            .is_some_and(|poll| poll.day == self.day);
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
            self.group_remember(id, MemoryTopic::Legitimacy, 8, 540, "Fresh mandate");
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
            let bloc = self.party_groups(id, &party);
            let coalition = self.assemble(id, &bloc);
            let title = self.party_name(content, id, &party);
            let p = self.polity_mut(id);
            p.coalition = coalition;
            p.office_since = day;
            p.next_reshuffle = day;
            p.bill = None;
            p.emergency_until = None;
            self.reverse_orders(content, id);
            self.group_remember(id, MemoryTopic::Unrest, -10, 240, "A new government");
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
                (-9, 8, -6)
            };
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                legitimacy,
                540,
                "Change at the top",
            );
            self.group_remember(id, MemoryTopic::Unrest, unrest, 240, "Contested succession");
            self.group_remember(id, MemoryTopic::Loyalty, loyalty, 365, "Change at the top");
            let p = self.polity_mut(id);
            p.succession = (settled - 15).max(40);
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
    pub(in crate::strategy) fn world_politics(&mut self, id: &CountryId, text: &str) {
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
                    (_, same) => same.conformed(&regime),
                };
                *law = next;
            }
            p.rollouts.retain(|c, r| p.laws[c] == r.law);
            p.challenge = None;
            p.side_bill = None;
            p.stage = stage_for(p.unrest, p.stage, false);
        }
        let seeds: Vec<GroupKind> = match &achieved {
            Some(t) => vec![t.leader],
            None if regime.competitive() => self.party_groups(id, &party),
            None => vec![],
        };
        let coalition = self.assemble(id, &seeds);
        self.polity_mut(id).coalition = coalition;
        self.conform_basic_law(id, achieved.as_ref().map(|t| t.cause));
        // The older workflow charges every constitutional change the same shock. A
        // settlement the country asked for wins most of that back at once.
        let relief = match achieved.as_ref().map(|t| t.cause) {
            Some(TransitionCause::Settlement | TransitionCause::Revolution) => 16,
            Some(TransitionCause::Coup) => 5,
            None => 0,
        };
        self.shift_approval(id, relief);
        self.group_remember(id, MemoryTopic::Legitimacy, 10, 540, "A new beginning");
        self.group_remember(id, MemoryTopic::Unrest, -18, 540, "A new beginning");
        self.polity_mut(id).succession = 55;
        self.restart_calendar(content, id);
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
        let cost = (self.gdp(content, id) * route.cost_bps.units_i64() / 10_000).max(1);
        let short = cost - self.countries[id].available_cash().0;
        let c = &mut **self.countries.get_mut(id).expect("country");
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

    fn shift_clout(&mut self, content: &Content, id: &CountryId) {
        let o = opening(id);
        let first = content.country(id).map_or(Statute::ParliamentaryRule, |d| {
            Statute::of_regime(&d.regime)
        });
        let mut change = self.society_pull(id);
        // Numbers count through society; money counts here.
        for (c, v) in change.iter_mut().zip(self.pop_voice(id)) {
            *c += v;
        }
        let p = self.polity(id);
        for s in p.statutes() {
            for (k, v) in s.definition().clout {
                change[*k as usize] += v;
            }
        }
        for s in opening_laws(id).chain([first]) {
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
        // Leaders retire or fall ill; the rest wait for a challenger.
        let due: Vec<GroupKind> = GroupKind::ALL
            .iter()
            .copied()
            .filter(|k| {
                self.day.units() - self.polity(id).group(*k).leader.since.units() > 700
                    && self.roll(&format!("leader:{}:{}", id.0, k.label()), 144) == 0
            })
            .collect();
        for k in due {
            self.replace_leader(id, k, "takes over");
        }
    }
    pub(super) fn replace_leader(&mut self, id: &CountryId, kind: GroupKind, how: &str) {
        let leader = self
            .successor(id, kind)
            .unwrap_or_else(|| self.fresh_leader(id, kind));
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
        // Even rivals give a new leadership time to prove itself.
        if self.day.units() - p.office_since.units() < 900 {
            by = by.max(0);
        }
        let c = &mut **self.countries.get_mut(id).expect("country");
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
    pub(in crate::strategy) fn refresh_effects(&mut self, _content: &Content, id: &CountryId) {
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
        p.law_effects(|kind, v| laws[slot(kind)] += v);
        for s in opening_laws(id) {
            for (kind, v) in s.definition().effects {
                laws[slot(*kind)] -= v * 100;
            }
        }
        // Halves round away from zero, so small laws are felt once they work.
        for v in &mut laws {
            *v = (*v + v.signum() * 50) / 100;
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
}
pub(super) fn law_key(category: LawCategory) -> String {
    format!("law:{}", category.label())
}
