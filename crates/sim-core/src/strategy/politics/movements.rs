//! Popular movements: how they start, grow, cool and end.
use super::engine::law_key;
use super::views::lower;
use super::*;

impl World {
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
    pub(super) fn review_movements(&mut self, id: &CountryId) {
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
                .map(|k| p.clout()[*k as usize] * (80 - p.group(*k).mood).clamp(10, 60) / 55)
                .sum();
            let target =
                (backers + (50 - approval) / if approval < 50 { 2 } else { 3 }).clamp(0, 90);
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
            // A small movement can be loud, but not a revolution.
            m.radicalism = (m.radicalism + heat).clamp(0, (25 + 2 * m.support).min(100));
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
    pub(super) fn start_movement(&mut self, id: &CountryId) {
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
    pub(super) fn add_movement(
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
}
