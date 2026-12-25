//! Clashes below war: shots at a border, aircraft too close, ships that collide. They
//! grow out of real quarrels, cost a few lives, and leave a choice: strike back, hold,
//! or pick up the telephone.
//!
//! Every incident is invented; odds, losses and rates are authored game values.
use super::super::views::{name, target_name};
use super::*;

simple_enum!(ClashKind {
    Border => "Border clash",
    Air => "Air incident",
    Sea => "Clash at sea",
});
simple_enum!(
    /// What a government does after the first shots.
    ClashAnswer {
        StrikeBack => "Strike back",
        Hold => "Hold the line",
        Hotline => "Use the hotline",
    }
);
/// Days before a matter settles itself by holding the line.
pub const CLASH_DAYS: u32 = 14;
/// Rounds of blow and counter-blow before both sides stop or go to war.
pub const CLASH_ROUNDS: i32 = 3;
pub const STRIKE_REST: u32 = 270;
const STRIKE_INFLUENCE: i32 = 20;
/// Opinion at or above which patrols keep out of each other's way.
const TENSE: i32 = -30;
const HISTORY: usize = 40;

/// A clash the player has to answer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Skirmish {
    pub id: u64,
    pub kind: ClashKind,
    /// Who fired first, as far as anybody can tell.
    pub began: CountryId,
    pub against: CountryId,
    /// Regional state or country where it happened.
    pub place: String,
    pub round: i32,
    pub since: CampaignDay,
    pub expires: CampaignDay,
    pub losses: [i64; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClashRecord {
    pub day: CampaignDay,
    pub kind: ClashKind,
    pub began: CountryId,
    pub against: CountryId,
    pub place: String,
    /// Ordered by a government rather than a nervous patrol.
    #[serde(default)]
    pub ordered: bool,
    pub text: String,
}
/// Odds of one answer, shown before it is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClashOdds {
    pub influence: i32,
    /// Percent chance that it goes the way it is meant to.
    pub chance: i32,
    pub good: &'static str,
    pub bad: &'static str,
    /// Percent chance that the other side strikes again.
    pub spiral: i32,
    pub reasons: Vec<(String, i32)>,
}
impl Skirmish {
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.began == id {
            &self.against
        } else {
            &self.began
        }
    }
}
impl ClashKind {
    fn branch(self) -> Branch {
        match self {
            Self::Border => Branch::Army,
            Self::Air => Branch::Air,
            Self::Sea => Branch::Navy,
        }
    }
}

impl World {
    /// Chance, in a thousand, that two governments' forces clash in a given month, and
    /// why. Empty when they have no quarrel or nowhere to meet.
    pub fn clash_risk(
        &self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
    ) -> Vec<(String, i32)> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        let opinion = state.opinion(a, b);
        let truce = state
            .relation(a, b)
            .and_then(|r| r.truce_until)
            .is_some_and(|d| d > self.day);
        let frozen = self.frozen_between(a, b).is_some();
        if a == b
            || opinion > TENSE
            || state.has_pact(a, b, Pact::Alliance)
            || state.at_war(a, b)
            || truce && !frozen
            || state.nations[a].overlord.as_ref() == Some(b)
            || state.nations[b].overlord.as_ref() == Some(a)
        {
            return vec![];
        }
        let mut parts: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.to_string(), v));
            }
        };
        let hot = self.hottest_dispute(a, b);
        if let Some((d, heat)) = hot {
            add(d, (heat - 30).max(0) / 2);
        }
        let near = rules.adjacent(a, b);
        if near {
            add("A shared border", 12);
        }
        if frozen {
            add("A war without a peace", 25);
        }
        if !near && !frozen && hot.is_none_or(|h| h.1 <= 30) {
            return vec![];
        }
        add("Bad blood", (TENSE - opinion) / 3);
        let armed = |c: &CountryId| state.nations[c].mobilisation != Mobilisation::Peacetime;
        if armed(a) || armed(b) {
            add("Armies on alert", 10);
        }
        if self.border_zone(a, b).is_some() {
            let sum: i32 = parts.iter().map(|p| p.1).sum();
            parts.push(("A demilitarised zone".into(), -sum / 2));
        }
        parts
    }
    fn clash_ground(&self, a: &CountryId, b: &CountryId, near: bool) -> (ClashKind, String) {
        let place = self.dispute_place(a, b);
        let draw = self.roll(&format!("clash:{}:{}:kind", a.0, b.0), 10);
        let ships = self.nation(a).navy.min(self.nation(b).navy) >= 8;
        let kind = match draw {
            0..=5 if near => ClashKind::Border,
            6..=7 if ships => ClashKind::Sea,
            _ if ships && !near && draw % 2 == 0 => ClashKind::Sea,
            _ => ClashKind::Air,
        };
        (kind, place.unwrap_or_else(|| b.0.clone()))
    }
    /// At most one clash a month grows out of the world's quarrels.
    pub(super) fn step_skirmishes(&mut self, content: &Content, ids: &[CountryId]) {
        if self.day.units() < 60 {
            return;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                let risk: i32 = self.clash_risk(content, a, b).iter().map(|p| p.1).sum();
                if risk <= 0
                    || self.roll(&format!("clash:{}:{}", a.0, b.0), 1000) >= risk.min(80)
                    || self.clashed_within(a, b, 90)
                {
                    continue;
                }
                let will = |c: &CountryId| self.assertiveness(content, c).max(0) + 10;
                let draw = self.roll(&format!("clash:{}:{}:who", a.0, b.0), will(a) + will(b));
                let (x, y) = if draw < will(a) { (a, b) } else { (b, a) };
                let (kind, place) = self.clash_ground(x, y, rules.adjacent(a, b));
                self.open_skirmish(content, x, y, kind, &place, false);
                return;
            }
        }
    }
    fn clashed_within(&self, a: &CountryId, b: &CountryId, days: u32) -> bool {
        self.th().clashes.iter().any(|c| {
            ((&c.began == a && &c.against == b) || (&c.began == b && &c.against == a))
                && self.day.units() - c.day.units() < days
        })
    }
    /// The first shots. The side fired on decides what happens next.
    pub(crate) fn open_skirmish(
        &mut self,
        content: &Content,
        began: &CountryId,
        against: &CountryId,
        kind: ClashKind,
        place: &str,
        ordered: bool,
    ) {
        if began == against || self.st().at_war(began, against) {
            return;
        }
        let day = self.day;
        let key = format!("clash:{}:{}", began.0, against.0);
        let lost = |n: i32| i64::from(self.roll(&format!("{key}:lost:{n}"), 40));
        let losses = [1 + lost(0), 3 + lost(1)];
        let (a, b) = (name(content, began), name(content, against));
        let here = target_name(content, place);
        let dead = losses[0] + losses[1];
        let text = match (kind, ordered) {
            (ClashKind::Border, false) => {
                format!("Border patrols of {a} and {b} open fire near {here}: {dead} dead.")
            }
            (ClashKind::Border, true) => {
                format!("Troops of {a} raid positions of {b} near {here}: {dead} dead.")
            }
            (ClashKind::Air, false) => {
                format!("Aircraft of {a} and {b} collide with intent near {here}: {dead} dead.")
            }
            (ClashKind::Air, true) => {
                format!("Aircraft of {a} strike a post of {b} near {here}: {dead} dead.")
            }
            (ClashKind::Sea, false) => {
                format!("Ships of {a} and {b} exchange fire off {here}: {dead} dead.")
            }
            (ClashKind::Sea, true) => {
                format!("Ships of {a} attack a patrol of {b} off {here}: {dead} dead.")
            }
        };
        self.shift_tension(1);
        self.st_mut().shift_opinion(began, against, -5);
        self.remember(began, against, "Shots fired", -5);
        self.add_ground(
            content,
            against,
            began,
            GroundKind::BorderIncident,
            Some(place),
            if ordered { 28 } else { 12 },
        );
        let records = &mut self.th_mut().clashes;
        records.push(ClashRecord {
            day,
            kind,
            began: began.clone(),
            against: against.clone(),
            place: place.into(),
            ordered,
            text: text.clone(),
        });
        if records.len() > HISTORY {
            records.remove(0);
        }
        let id = self.st_mut().allocate();
        let clash = Skirmish {
            id,
            kind,
            began: began.clone(),
            against: against.clone(),
            place: place.into(),
            round: 1,
            since: day,
            expires: CampaignDay::new(day.units() + CLASH_DAYS),
            losses,
        };
        self.world_news(&[began, against], &text);
        self.next_answer(content, clash, against.clone());
    }
    /// Ask the player, or let another government decide on the spot.
    fn next_answer(&mut self, content: &Content, clash: Skirmish, by: CountryId) {
        let player = self.player.clone();
        // Whoever fired first may be the player; then the other side answers first.
        if by == player {
            self.th_mut().skirmishes.push(clash);
            return;
        }
        let answer = self.ai_clash_answer(content, &clash, &by);
        self.play_clash(content, clash, &by, answer);
    }
    fn ai_clash_answer(&self, content: &Content, clash: &Skirmish, by: &CountryId) -> ClashAnswer {
        let foe = clash.other(by);
        let opinion = self.st().opinion(by, foe);
        let anger = self.clash_anger(content, by, foe, clash.kind);
        let draw = self.roll(&format!("clash:{}:{}:{}", clash.id, by.0, clash.round), 100);
        if draw < anger {
            ClashAnswer::StrikeBack
        } else if draw < 84 + opinion / 5 && self.nation(by).influence >= 500 {
            ClashAnswer::Hotline
        } else {
            ClashAnswer::Hold
        }
    }
    /// Percent chance that a government answers fire with fire.
    fn clash_anger(
        &self,
        content: &Content,
        by: &CountryId,
        foe: &CountryId,
        kind: ClashKind,
    ) -> i32 {
        let nuclear = if self.nuclear_power(content, foe) {
            14
        } else {
            0
        };
        (self.assertiveness(content, by) / 2 - self.st().opinion(by, foe) / 5
            + self.blow_odds(by, foe, kind).1 / 2
            - 26
            - self.nation(by).exhaustion / 2
            - nuclear)
            .clamp(3, 45)
    }
    /// What one answer costs and how likely it is to work.
    pub fn clash_odds(
        &self,
        content: &Content,
        clash: &Skirmish,
        me: &CountryId,
        answer: ClashAnswer,
    ) -> ClashOdds {
        let foe = clash.other(me);
        match answer {
            ClashAnswer::StrikeBack => {
                let (reasons, chance) = self.blow_odds(me, foe, clash.kind);
                ClashOdds {
                    influence: 8,
                    chance,
                    good: "They lose face and you win some: +3 and −3 prestige",
                    bad: "The answer goes wrong: −4 prestige and more dead",
                    spiral: self.spiral(content, clash.round, foe),
                    reasons,
                }
            }
            ClashAnswer::Hold => ClashOdds {
                influence: 0,
                chance: 80,
                good: "It ends there, and you keep your grounds for complaint",
                bad: "It looks like weakness: −1 prestige",
                spiral: 0,
                reasons: vec![],
            },
            ClashAnswer::Hotline => {
                let mut reasons = vec![("A direct line".to_string(), 60)];
                let mut add = |l: &str, v: i32| {
                    if v != 0 {
                        reasons.push((l.to_string(), v));
                    }
                };
                add("Opinion between you", self.st().opinion(me, foe) / 4);
                add("Their trust in your word", self.trust(foe, me) / 6);
                add(
                    "Embassies to work through",
                    if self.ties(me, foe) >= Ties::Embassy {
                        10
                    } else {
                        0
                    },
                );
                add("How far it has gone", -8 * (clash.round - 1));
                let chance = reasons.iter().map(|r| r.1).sum::<i32>().clamp(20, 95);
                ClashOdds {
                    influence: 5,
                    chance,
                    good: "Both sides step back: +6 opinion, and no grounds for war remain",
                    bad: "They let it ring: −2 prestige",
                    spiral: 0,
                    reasons,
                }
            }
        }
    }
    fn blow_odds(
        &self,
        me: &CountryId,
        foe: &CountryId,
        kind: ClashKind,
    ) -> (Vec<(String, i32)>, i32) {
        let (a, b) = (self.nation(me), self.nation(foe));
        let branch = kind.branch();
        let mut reasons = vec![("An even fight".to_string(), 50)];
        let mut add = |l: String, v: i32| {
            if v != 0 {
                reasons.push((l, v));
            }
        };
        add(
            format!("{} strength", branch.label()),
            edge(a.force(branch), b.force(branch)) / 3,
        );
        add("Readiness".into(), (a.readiness - b.readiness) / 4);
        let chance = reasons.iter().map(|r| r.1).sum::<i32>().clamp(15, 85);
        (reasons, chance)
    }
    fn spiral(&self, content: &Content, round: i32, foe: &CountryId) -> i32 {
        (10 + 8 * round + self.assertiveness(content, foe) / 2).clamp(8, 60)
    }
    fn play_clash(
        &mut self,
        content: &Content,
        mut clash: Skirmish,
        me: &CountryId,
        answer: ClashAnswer,
    ) {
        let foe = clash.other(me).clone();
        let odds = self.clash_odds(content, &clash, me, answer);
        let key = format!("clash:{}:{}:{}", clash.id, clash.round, me.0);
        let works = self.roll(&format!("{key}:works"), 100) < odds.chance;
        let (us, them) = (name(content, me), name(content, &foe));
        let place = clash.place.clone();
        match answer {
            ClashAnswer::Hold => {
                if !works {
                    self.nation_mut(me).gain_prestige(-1);
                }
                self.clash_news(
                    me,
                    &foe,
                    format!("{us} reinforces its posts and holds its fire. The clash with {them} ends there."),
                );
            }
            ClashAnswer::Hotline => {
                if works {
                    self.st_mut().shift_opinion(me, &foe, 6);
                    self.shift_tension(-1);
                    let drop = |g: &Ground| {
                        g.kind == GroundKind::BorderIncident
                            && ((&g.holder == me && g.against == foe)
                                || (g.holder == foe && &g.against == me))
                            && g.place.as_deref() == Some(place.as_str())
                    };
                    self.th_mut().grounds.retain(|g| !drop(g));
                    self.clash_news(
                        me,
                        &foe,
                        format!("{us} and {them} settle the clash over the hotline."),
                    );
                } else {
                    self.nation_mut(me).gain_prestige(-2);
                    self.clash_news(
                        me,
                        &foe,
                        format!("{us} calls {them} but receives no answer."),
                    );
                }
            }
            ClashAnswer::StrikeBack => {
                let branch = clash.kind.branch();
                let more = 5 + i64::from(self.roll(&format!("{key}:lost"), 120));
                let mine = usize::from(me != &clash.began);
                clash.losses[if works { 1 - mine } else { mine }] += more;
                let (up, down) = if works { (me, &foe) } else { (&foe, me) };
                self.nation_mut(up).gain_prestige(if works { 3 } else { 1 });
                self.nation_mut(down)
                    .gain_prestige(if works { -3 } else { -4 });
                let force = self.nation_mut(down).force_mut(branch);
                *force = (*force - 1).max(0);
                self.st_mut().shift_opinion(me, &foe, -8);
                self.shift_tension(2);
                self.add_ground(
                    content,
                    &foe,
                    me,
                    GroundKind::BorderIncident,
                    Some(&place),
                    20,
                );
                self.clash_news(
                    me,
                    &foe,
                    if works {
                        format!("{us} strikes back at {them} and hits hard: {more} dead.")
                    } else {
                        format!("{us} strikes back at {them} and is beaten off: {more} dead.")
                    },
                );
                let again = self.roll(&format!("{key}:again"), 100) < odds.spiral;
                if again && clash.round < CLASH_ROUNDS {
                    clash.round += 1;
                    clash.since = self.day;
                    clash.expires = CampaignDay::new(self.day.units() + CLASH_DAYS);
                    if foe == self.player {
                        self.next_answer(content, clash, foe);
                    } else {
                        self.play_clash(content, clash, &foe, ClashAnswer::StrikeBack);
                    }
                } else if again {
                    // Three rounds is not an accident any more.
                    for (x, y) in [(me, &foe), (&foe, me)] {
                        self.add_ground(
                            content,
                            x,
                            y,
                            GroundKind::BorderIncident,
                            Some(&place),
                            35,
                        );
                    }
                    self.shift_tension(3);
                    self.clash_news(
                        me,
                        &foe,
                        format!(
                            "{us} and {them} are one step from war. Both have their reasons now."
                        ),
                    );
                }
            }
        }
    }
    /// Only the two sides hear how it went on; the world heard how it began.
    fn clash_news(&mut self, a: &CountryId, b: &CountryId, text: String) {
        let player = self.player.clone();
        for id in [a, b] {
            self.event(id, id == &player, text.clone());
        }
    }
    pub(super) fn clash_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        clash: u64,
        answer: ClashAnswer,
        q: &mut Quote,
    ) -> Result<(), String> {
        let c = self
            .th()
            .skirmishes
            .iter()
            .find(|c| c.id == clash)
            .filter(|_| actor == &self.player)
            .ok_or("That matter is settled.")?;
        let odds = self.clash_odds(content, c, actor, answer);
        q.influence = odds.influence;
        q.lines.push(format!("{}%: {}", odds.chance, odds.good));
        q.lines
            .push(format!("{}%: {}", 100 - odds.chance, odds.bad));
        if odds.spiral > 0 {
            let them = name(content, c.other(actor));
            q.lines.push(if c.round < CLASH_ROUNDS {
                format!("{}%: {them} strikes again", odds.spiral)
            } else {
                format!(
                    "{}%: it goes to the edge of war, with grounds on both sides",
                    odds.spiral
                )
            });
            q.lines.push(format!(
                "{them} gains grounds for war: an armed incident; +2 world tension"
            ));
        }
        Ok(())
    }
    pub(super) fn answer_clash(&mut self, content: &Content, id: u64, answer: ClashAnswer) {
        let list = &mut self.th_mut().skirmishes;
        let Some(index) = list.iter().position(|c| c.id == id) else {
            return;
        };
        let clash = list.remove(index);
        let me = self.player.clone();
        if !self.st().at_war(&clash.began, &clash.against) {
            self.play_clash(content, clash, &me, answer);
        }
    }
    /// Unanswered clashes end with both sides holding.
    pub(in crate::strategy) fn lapse_skirmishes(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<u64> = self
            .th()
            .skirmishes
            .iter()
            .filter(|c| c.expires <= day)
            .map(|c| c.id)
            .collect();
        for id in due {
            self.answer_clash(content, id, ClashAnswer::Hold);
        }
        let open: Vec<u64> = self
            .th()
            .skirmishes
            .iter()
            .filter(|c| self.st().at_war(&c.began, &c.against))
            .map(|c| c.id)
            .collect();
        self.th_mut().skirmishes.retain(|c| !open.contains(&c.id));
    }

    // ---- Ordered strikes ---------------------------------------------------------

    pub(super) fn strike_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        kind: ClashKind,
        q: &mut Quote,
    ) -> Result<(), String> {
        let state = self.st();
        let rules = content.strategy.as_ref().expect("strategy rules");
        let them = name(content, target);
        if actor == target || !state.nations.contains_key(target) {
            return Err("Choose another government.".into());
        }
        if state.at_war(actor, target) {
            return Err(format!("You are already at war with {them}."));
        }
        if state.nations[actor].overlord.is_some() {
            return Err("A client starts no fights of its own.".into());
        }
        for pact in [Pact::Alliance, Pact::Nonaggression] {
            if state.has_pact(actor, target, pact) {
                return Err(format!(
                    "The {} with {them} forbids it.",
                    pact.label().to_lowercase()
                ));
            }
        }
        if state.nations[target].overlord.as_ref() == Some(actor) {
            return Err(format!("{them} is your client."));
        }
        if let Some(until) = state
            .relation(actor, target)
            .and_then(|r| r.truce_until)
            .filter(|d| *d > self.day)
        {
            return Err(format!(
                "A truce with {them} holds until {}.",
                spelled(until)
            ));
        }
        if state.nations[actor]
            .disarmed_until
            .is_some_and(|d| d > self.day)
        {
            return Err("Disarmament terms forbid it.".into());
        }
        let near = rules.adjacent(actor, target);
        if kind == ClashKind::Border && !near {
            return Err(format!("You share no border with {them}."));
        }
        if !near && Self::projection(self.nation(actor)) < 20 {
            return Err(format!(
                "{them} is out of reach of your ships and aircraft."
            ));
        }
        if self.nation(actor).force(kind.branch()) < 5 {
            return Err(format!(
                "Your {} is too small for it.",
                kind.branch().label().to_lowercase()
            ));
        }
        if let Some(last) = self
            .th()
            .clashes
            .iter()
            .rev()
            .find(|c| c.ordered && &c.began == actor)
        {
            let next = last.day.units() + STRIKE_REST;
            if next > self.day.units() {
                return Err(format!(
                    "Your forces struck only recently. The next strike can go in from {}.",
                    spelled(CampaignDay::new(next))
                ));
            }
        }
        let (_, chance) = self.blow_odds(actor, target, kind);
        let weight: i32 = Self::ground_weights(&self.war_grounds(content, actor, target)).sum();
        q.influence = STRIKE_INFLUENCE;
        q.lines = vec![
            format!("{chance}%: it succeeds. +4 prestige; they lose 2 strength and 4 prestige"),
            format!(
                "{}%: it fails. −5 prestige and 1 strength lost",
                100 - chance
            ),
            format!(
                "{}% that they strike back; it can grow into war",
                self.clash_anger(content, target, actor, kind)
            ),
            format!("+{} infamy, +3 world tension", strike_infamy(weight)),
            format!("{them} gains grounds for war: −15 opinion"),
        ];
        Ok(())
    }
    pub(super) fn launch_strike(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        kind: ClashKind,
    ) {
        let (_, chance) = self.blow_odds(id, target, kind);
        let weight: i32 = Self::ground_weights(&self.war_grounds(content, id, target)).sum();
        let them = name(content, target);
        let works = self.roll(&format!("strike:{}:{}", id.0, target.0), 100) < chance;
        let branch = kind.branch();
        self.add_infamy(id, strike_infamy(weight), &format!("Struck at {them}"));
        self.raise_alarm(content, id, &target.0, 3, &format!("Strike against {them}"));
        self.shift_tension(2);
        self.st_mut().shift_opinion(id, target, -10);
        let (loser, points) = if works { (target, 2) } else { (id, 1) };
        let force = self.nation_mut(loser).force_mut(branch);
        *force = (*force - points).max(0);
        self.nation_mut(id)
            .gain_prestige(if works { 4 } else { -5 });
        if works {
            self.nation_mut(target).gain_prestige(-4);
        }
        // Raiding across a demilitarised border breaks the treaty that made it.
        if let Some(zone) = self
            .border_zone(id, target)
            .filter(|c| &c.bound == id)
            .map(|c| c.id)
        {
            self.break_clause(content, zone, true);
        }
        let player = self.player.clone();
        self.event(
            id,
            id == &player,
            if works {
                format!("The strike against {them} succeeds.")
            } else {
                format!("The strike against {them} fails.")
            },
        );
        let place = target.0.clone();
        self.open_skirmish(content, id, target, kind, &place, true);
    }
    /// A government with a quarrel, good odds and some nerve now and then sends a message.
    pub(super) fn ai_strike(&mut self, content: &Content, id: &CountryId) {
        let will = self.assertiveness(content, id);
        if will < 25
            || self.nation(id).influence < 6_000
            || self.nation(id).exhaustion > 15
            || self.roll(&format!("ai:{}:strike", id.0), 1000) >= will / 2
        {
            return;
        }
        let new = self.player_is_new(content);
        let target = self
            .st()
            .nations
            .keys()
            .filter(|c| {
                *c != id
                    && self.st().opinion(id, c) <= -50
                    && !self.nuclear_power(content, c)
                    && !(new && *c == &self.player)
                    && !self.clash_risk(content, id, c).is_empty()
            })
            .min_by_key(|c| (self.st().opinion(id, c), (*c).clone()))
            .cloned();
        if let Some(target) = target {
            self.ai_strike_at(content, id, &target);
        }
    }
    /// Send an armed message if one of the ways to do so is likely to work.
    pub(super) fn ai_strike_at(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> bool {
        ClashKind::ALL
            .iter()
            .map(|k| (self.blow_odds(id, target, *k).1, *k))
            .max()
            .filter(|(odds, _)| *odds >= 55)
            .is_some_and(|(_, kind)| {
                let target = target.clone();
                self.ai_order(
                    content,
                    id,
                    StrategyAction::Theatre(TheatreOrder::Strike { target, kind }),
                )
            })
    }
    pub(super) fn skirmishes_valid(&self, content: &Content) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        let rules = content.strategy.as_ref().expect("rules");
        let place = |p: &String| known(&CountryId(p.clone())) || rules.minor(p).is_some();
        state.theatre.skirmishes.iter().all(|c| {
            c.id < state.next_id
                && known(&c.began)
                && known(&c.against)
                && c.began != c.against
                && (c.began == self.player || c.against == self.player)
                && (1..=CLASH_ROUNDS).contains(&c.round)
                && c.losses.iter().all(|l| *l >= 0)
                && place(&c.place)
        }) && state.theatre.clashes.len() <= HISTORY
            && state
                .theatre
                .clashes
                .iter()
                .all(|c| known(&c.began) && known(&c.against) && place(&c.place))
    }
}
fn strike_infamy(weight: i32) -> i32 {
    if weight >= THIN_CASE { 2 } else { 5 }
}
