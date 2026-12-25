//! Popular movements: how they start, grow, cool and end.
use super::engine::law_key;
use super::views::lower;
use super::*;

/// Rest before anyone can fill a square with a demand that has just faded.
const TIRED_DAYS: u32 = 420;

/// Marks a field whose last movement ran out of breath.
pub(super) fn tired_key(category: LawCategory) -> String {
    format!("tired:{}", category.label())
}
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
        let asked = self.current_pull(id, law);
        ((sum / 3 + asked - p.order().max(0) / 2).max(0), best.1)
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
                .filter(|k| self.law_taste(id, **k, m.law) > self.law_taste(id, **k, against) + 49)
                .map(|k| p.clout()[*k as usize] * (80 - p.group(*k).mood).clamp(10, 60) / 55)
                .sum();
            let people = self.people_pull(id, m);
            let mut target =
                (backers + people + (50 - approval) / if approval < 50 { 2 } else { 3 })
                    .clamp(0, 90);
            if self.movement_step(id, m.id) == MovementStep::Underground {
                target = target * 7 / 10;
            }
            m.support += (target - m.support).clamp(-6, 6);
            let leader = p.group(m.leader);
            let mut heat =
                3 + self.agitator_lift(id, m.id).1 + (45 - legitimacy).max(0) / 8 - order / 8;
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
        let mut tired = vec![];
        next.retain(|m| {
            let alive = m.support >= 7 && (m.radicalism > 0 || m.support >= 15);
            if !alive {
                if !m.defending {
                    tired.push(m.law.category());
                }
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
        // The same banner does not come out of the cupboard the next month.
        for category in tired {
            self.set_politics_cooldown(id, tired_key(category), TIRED_DAYS);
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
                || p.law_open(d.law).is_err()
                || p.cooldowns.contains_key(&tired_key(category))
                || !d.law.has_a_public(&p.regime, p.legitimacy)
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
            && self.roll(&format!("movement:for:{}", id.0), 100) < (demand / 2).min(24)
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
        self.record_politics(id, false, text);
    }
    /// Drop movements that got their way or lost their point.
    pub(in crate::strategy) fn prune_movements(&mut self, id: &CountryId) {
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

political_enum!(
    /// How far a movement has come. Every one starts with paper.
    MovementStep {
        Petition => "Petition", Organising => "Organising", Marches => "Marches",
        GeneralStrike => "General strike", Underground => "Underground",
    }
);
political_enum!(
    /// Smaller things a movement will take while it waits for the law.
    MovementAsk { Relief => "Relief payments", Amnesty => "Amnesty", Hearing => "Public hearing" }
);
/// What the wider rules know about one movement, kept beside it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MovementLife {
    pub movement: u64,
    pub law: Statute,
    pub step: MovementStep,
    pub since: CampaignDay,
    /// Percent of the country that marches the other way.
    pub counter: i32,
    pub settled: Vec<MovementAsk>,
}
impl MovementStep {
    /// Percent of a movement's anger that reaches the streets.
    pub fn weight(self) -> i32 {
        match self {
            Self::Petition | Self::Underground => 60,
            Self::Organising => 75,
            Self::Marches => 95,
            Self::GeneralStrike => 110,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Petition => "Supporters collect signatures and write to officials.",
            Self::Organising => "The movement opens offices and collects dues.",
            Self::Marches => "Large demonstrations take place every weekend.",
            Self::GeneralStrike => "Railways, ports and factories are at a standstill.",
            Self::Underground => "Members meet in secret and distribute banned leaflets.",
        }
    }
    /// What would bring the next stage.
    pub fn next(self) -> &'static str {
        match self {
            Self::Petition => "Organises after two months at 12% support",
            Self::Organising => "Marches at 18% support and 30 radicalism",
            Self::Marches => "Strikes at 20% support and 45 radicalism, if workers join",
            Self::GeneralStrike => "Tires after two months and returns to marching",
            Self::Underground => "Resurfaces after eight months, sooner if the press is free",
        }
    }
}
impl World {
    pub fn movement_step(&self, id: &CountryId, movement: u64) -> MovementStep {
        self.politics_of(id)
            .and_then(|p| p.society.life(movement))
            .map_or(MovementStep::Petition, |l| l.step)
    }
    /// The law a movement wants gone, or the one it wants back.
    fn movement_against(&self, id: &CountryId, m: &PopularMovement) -> Statute {
        let p = self.polity(id);
        let current = p.law(m.law.category());
        p.bill
            .as_ref()
            .map(|b| b.law)
            .filter(|l| m.defending && l.category() == m.law.category())
            .unwrap_or(current)
    }
    /// Social groups with a stake, strongest first: for the movement, then against it.
    pub fn movement_sides(
        &self,
        id: &CountryId,
        m: &PopularMovement,
    ) -> (Vec<SocialGroup>, Vec<SocialGroup>) {
        let against = self.movement_against(id, m);
        let mut stakes: Vec<(i32, SocialGroup)> = SocialGroup::ALL
            .iter()
            .map(|g| {
                (
                    self.social_taste(id, *g, m.law) - self.social_taste(id, *g, against),
                    *g,
                )
            })
            .collect();
        stakes.sort_by_key(|(v, g)| (-v.abs(), *g));
        let side = |sign: i32| {
            stakes
                .iter()
                .filter(|(v, _)| v * sign >= 40)
                .map(|(_, g)| *g)
                .collect()
        };
        (side(1), side(-1))
    }
    /// Support an answer by force would cost this movement.
    pub(super) fn force_on(&self, id: &CountryId, movement: u64) -> i32 {
        let force = self.repression_force(id);
        if self.movement_step(id, movement) == MovementStep::Underground {
            force / 2
        } else {
            force
        }
    }
    /// Where nobody may print or march, a beaten movement goes into the cellars.
    pub(super) fn goes_underground(&self, id: &CountryId) -> bool {
        matches!(
            self.law_in_force(id, LawCategory::Speech),
            Statute::StatePress | Statute::LicensedPress
        )
    }
    pub(super) fn drive_underground(&mut self, id: &CountryId, movement: u64) {
        if !self.goes_underground(id) {
            return;
        }
        let day = self.day;
        if let Some(l) = self
            .polity_mut(id)
            .society
            .lives
            .iter_mut()
            .find(|l| l.movement == movement)
        {
            l.step = MovementStep::Underground;
            l.since = day;
            l.counter = 0;
        }
    }
    /// Change in the support a movement is heading for, from people rather than groups.
    pub(super) fn people_pull(&self, id: &CountryId, m: &PopularMovement) -> i32 {
        let counter = self.polity(id).society.life(m.id).map_or(0, |l| l.counter);
        self.agitator_lift(id, m.id).0 + self.current_pull(id, m.law) / 2 - counter / 4
    }
    pub(super) fn step_lives(&mut self, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let (kept, ended): (Vec<_>, Vec<_>) = p
            .society
            .lives
            .iter()
            .cloned()
            .partition(|l| p.movements.iter().any(|m| m.id == l.movement));
        let won: Vec<MovementLife> = ended
            .into_iter()
            .filter(|l| p.law(l.law.category()) == l.law)
            .collect();
        let movements = p.movements.clone();
        self.polity_mut(id).society.lives = kept;
        for l in won {
            self.celebrate(id, &l);
        }
        for m in &movements {
            self.step_life(id, m, day);
        }
    }
    /// A victory makes its speakers famous and takes the heat out of the cause.
    fn celebrate(&mut self, id: &CountryId, l: &MovementLife) {
        let soon = CampaignDay::new(self.day.units() + 60);
        let s = &mut self.polity_mut(id).society;
        for a in &mut s.agitators {
            if a.movement == Some(l.movement) {
                a.popularity = (a.popularity + 10).min(100);
                a.movement = None;
            }
        }
        for c in &mut s.currents {
            if c.cause.laws().contains(&l.law) && c.since < soon {
                c.until = c.until.min(soon);
            }
        }
    }
    fn step_life(&mut self, id: &CountryId, m: &PopularMovement, day: CampaignDay) {
        let mut l = self
            .polity(id)
            .society
            .life(m.id)
            .cloned()
            .unwrap_or(MovementLife {
                movement: m.id,
                law: m.law,
                step: MovementStep::Petition,
                since: day,
                counter: 0,
                settled: vec![],
            });
        let age = day.units() - l.since.units();
        let (friends, foes) = self.movement_sides(id, m);
        let workers = m.leader == GroupKind::Labour || friends.contains(&SocialGroup::Workers);
        use MovementStep::*;
        let next = match l.step {
            Petition if age >= 60 && m.support >= 12 => Organising,
            Organising if age >= 60 && m.support >= 18 && m.radicalism >= 30 => Marches,
            Marches if m.support < 14 || m.radicalism < 18 => Organising,
            Marches if age >= 60 && workers && m.support >= 20 && m.radicalism >= 45 => {
                GeneralStrike
            }
            GeneralStrike if age >= 60 => Marches,
            Underground
                if age >= 240 && m.support >= 15 || age >= 60 && !self.goes_underground(id) =>
            {
                Organising
            }
            same => same,
        };
        let title = lower(&movement_title(m));
        if next != l.step {
            let news = match (l.step, next) {
                (_, GeneralStrike) => Some(format!(
                    "A general strike begins. Its banners read: {title}."
                )),
                (GeneralStrike, _) => Some(format!(
                    "The strike fund is empty and the general strike ends. The demand stays: {title}."
                )),
                (Underground, _) => Some(format!(
                    "A banned movement is out of the cellars again. Its banners read: {title}."
                )),
                (_, Marches) => Some(format!("The marches begin. The banners read: {title}.")),
                _ => None,
            };
            if l.step == GeneralStrike
                && let Some(m) = self
                    .polity_mut(id)
                    .movements
                    .iter_mut()
                    .find(|x| x.id == m.id)
            {
                m.support = (m.support - 6).max(0);
                m.radicalism = (m.radicalism - 8).max(0);
            }
            l.step = next;
            l.since = day;
            if let Some(text) = news {
                self.record_politics(id, next == GeneralStrike, text);
            }
        }
        // Loud streets wake up those who like things as they are.
        let target = if matches!(l.step, Marches | GeneralStrike) {
            let strengths = {
                let p = self.polity(id);
                p.society.strengths(&p.statutes().collect::<Vec<_>>())
            };
            foes.iter()
                .filter(|g| !g.shared())
                .map(|g| strengths[*g as usize])
                .sum::<i32>()
                / 2
        } else {
            0
        };
        let quiet = l.counter < 10;
        l.counter = (l.counter + (target - l.counter).clamp(-5, 4)).clamp(0, 100);
        if quiet
            && l.counter >= 10
            && let Some(who) = foes.first()
        {
            self.record_politics(
                id,
                false,
                format!("{} march the other way: against {title}.", who.label()),
            );
        }
        let lives = &mut self.polity_mut(id).society.lives;
        match lives.iter_mut().find(|x| x.movement == m.id) {
            Some(slot) => *slot = l,
            None => lives.push(l),
        }
    }

    // ---- Smaller answers -------------------------------------------------------

    fn jailed_or_exiled(&self, id: &CountryId, movement: u64) -> Vec<u64> {
        self.agitators_of(id)
            .iter()
            .filter(|a| {
                a.movement == Some(movement)
                    && (a.away() || matches!(a.place, Place::Prison { .. }))
            })
            .map(|a| a.id)
            .collect()
    }
    pub(super) fn settle_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        movement: u64,
        ask: MovementAsk,
    ) -> Result<Quote, String> {
        let m = self.movement(actor, movement)?;
        let done = self
            .polity(actor)
            .society
            .life(movement)
            .is_some_and(|l| l.settled.contains(&ask));
        if done {
            return Err("You have already granted that. Now they want the law.".into());
        }
        let mut q = Quote::default();
        match ask {
            MovementAsk::Relief => {
                if !matches!(
                    m.law.category(),
                    LawCategory::Economy
                        | LawCategory::Trade
                        | LawCategory::Taxation
                        | LawCategory::Labour
                        | LawCategory::Welfare
                        | LawCategory::Schools
                        | LawCategory::Health
                        | LawCategory::Pensions
                        | LawCategory::Land
                        | LawCategory::Resources
                ) {
                    return Err("This one is not about money.".into());
                }
                q.cash = Money(super::super::views::bps(content, actor, 4).max(1));
                q.lines = vec!["−5% support and −12 radicalism".into()];
            }
            MovementAsk::Amnesty => {
                if self.jailed_or_exiled(actor, movement).is_empty() {
                    return Err("None of its leaders is in prison or abroad.".into());
                }
                q.influence = 5;
                q.lines = vec![
                    "Its leaders come home free".into(),
                    "−15 radicalism, +3 legitimacy for a year".into(),
                ];
            }
            MovementAsk::Hearing => {
                q.influence = 8;
                q.lines = vec!["−8 radicalism, +2 legitimacy for six months".into()];
            }
        }
        q.lines.push("Works once for each movement".into());
        Ok(q)
    }
    pub(super) fn settle_movement(
        &mut self,
        id: &CountryId,
        movement: u64,
        ask: MovementAsk,
    ) -> Result<String, String> {
        let m = self.movement(id, movement)?.clone();
        let title = lower(&movement_title(&m));
        let (support, heat, text) = match ask {
            MovementAsk::Relief => (-5, -12, format!("Relief is paid out: {title}.")),
            MovementAsk::Amnesty => {
                let freed = self.jailed_or_exiled(id, movement);
                for a in &mut self.polity_mut(id).society.agitators {
                    if freed.contains(&a.id) {
                        a.place = Place::Home;
                    }
                }
                self.group_remember(id, MemoryTopic::Legitimacy, 3, 365, "Prisoners freed");
                (0, -15, format!("An amnesty for the movement: {title}."))
            }
            MovementAsk::Hearing => {
                self.group_remember(id, MemoryTopic::Legitimacy, 2, 180, "A public hearing");
                (
                    0,
                    -8,
                    format!(
                        "The government holds a public hearing on the movement's demands: {title}."
                    ),
                )
            }
        };
        self.sway_movement(id, Some(movement), support, heat);
        if self.polity(id).society.life(movement).is_none() {
            let day = self.day;
            self.step_life(id, &m, day);
        }
        if let Some(l) = self
            .polity_mut(id)
            .society
            .lives
            .iter_mut()
            .find(|l| l.movement == movement)
        {
            l.settled.push(ask);
        }
        Ok(text)
    }
    pub(super) fn rally_terms(&self, actor: &CountryId, movement: u64) -> Result<Quote, String> {
        let m = self.movement(actor, movement)?;
        if let Some(day) = self.polity(actor).cooldowns.get("rally") {
            return Err(format!(
                "A rally took place recently. Try again from {}.",
                spelled(*day)
            ));
        }
        let (_, foes) = self.movement_sides(actor, m);
        let who = foes
            .first()
            .ok_or("Nobody feels strongly enough to march against them.")?;
        let step = self.movement_step(actor, movement);
        if !matches!(step, MovementStep::Marches | MovementStep::GeneralStrike) {
            return Err("There are no marches to answer yet.".into());
        }
        Ok(Quote {
            influence: 10,
            lines: vec![
                format!(
                    "{} and their friends fill the other side of the square",
                    who.label()
                ),
                "+20 counter-march, which takes up to 5% off the movement's support".into(),
                "+6 radicalism: rival crowds raise tension".into(),
            ],
            ..Default::default()
        })
    }
    pub(super) fn rally_against(
        &mut self,
        id: &CountryId,
        movement: u64,
    ) -> Result<String, String> {
        let title = lower(&movement_title(self.movement(id, movement)?));
        self.set_politics_cooldown(id, "rally".into(), 180);
        self.sway_movement(id, Some(movement), 0, 6);
        if let Some(l) = self
            .polity_mut(id)
            .society
            .lives
            .iter_mut()
            .find(|l| l.movement == movement)
        {
            l.counter = (l.counter + 20).min(100);
        }
        Ok(format!("A counter-march sets out: against {title}."))
    }
}
