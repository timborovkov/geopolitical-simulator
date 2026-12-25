//! Grounds for war: what one government can hold against another, where it came from,
//! how convincing it is, and what a war fought over it may ask for.
//!
//! Kinds, strengths and lifetimes are authored game values.
use super::super::views::name;
use super::*;

simple_enum!(
    /// Why a government says it may use force. Every kind comes from something that happened.
    GroundKind {
        AllyAttacked => "Attack on a friend",
        BrokenTreaty => "Broken treaty",
        BrokenCeasefire => "Broken ceasefire",
        BrokenPeace => "Broken peace terms",
        BorderIncident => "Armed incident",
        ExposedOperation => "Agents exposed",
        ForgedEvidence => "Evidence of a plot",
        EmbassyAffair => "Embassy affair",
        RefusedDemand => "Refused demand",
        ContestedState => "Contested state",
        CouncilMandate => "Council mandate",
        ClientRebellion => "A client's rebellion",
        Liberation => "Occupied land",
        FrozenConflict => "Unfinished war",
        LostProvince => "Lost province",
        PreparedCase => "Prepared case",
        WeaponsProgramme => "Weapons programme",
        NuclearUse => "Use of nuclear weapons",
        ClosedStrait => "Closed sea lane",
    }
);
impl GroundKind {
    /// Days until nobody finds it convincing any more.
    pub fn life(self) -> u32 {
        match self {
            Self::BorderIncident | Self::ExposedOperation | Self::EmbassyAffair => 540,
            Self::RefusedDemand => 365,
            Self::ClosedStrait => 540,
            Self::BrokenCeasefire => 730,
            Self::ClientRebellion => 1825,
            Self::LostProvince => 3650,
            _ => 1095,
        }
    }
    /// War goals that follow from it. Asking for more looks like greed.
    pub fn permits(self) -> &'static [WarGoal] {
        use WarGoal::*;
        match self {
            Self::AllyAttacked
            | Self::BrokenCeasefire
            | Self::BrokenPeace
            | Self::CouncilMandate
            | Self::NuclearUse => &[Humiliate, Reparations, Disarm],
            Self::Liberation | Self::WeaponsProgramme => &[Humiliate, Disarm],
            Self::ClientRebellion => &[Humiliate, Client],
            Self::BorderIncident
            | Self::ExposedOperation
            | Self::ForgedEvidence
            | Self::ContestedState => &[Humiliate],
            _ => &[Humiliate, Reparations],
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::AllyAttacked => "They attacked a country you stand by.",
            Self::BrokenTreaty => "They signed, and did not keep their word.",
            Self::BrokenCeasefire => "They fired while the guns were meant to be silent.",
            Self::BrokenPeace => "They broke the terms that ended the last war.",
            Self::BorderIncident => "Their forces fired on yours, and people died.",
            Self::ExposedOperation => "Their agents were caught at work in your country.",
            Self::ForgedEvidence => "Your own service wrote the papers. That may come out.",
            Self::EmbassyAffair => "They broke off relations and sent your diplomats home.",
            Self::RefusedDemand => "You made a demand in public and they let it lapse.",
            Self::ContestedState => "You both claim the leading part there, and nobody gives way.",
            Self::CouncilMandate => "The world council has spoken against them.",
            Self::ClientRebellion => "They answered to you and threw it off.",
            Self::Liberation => "Their soldiers stand in a country that matters to you.",
            Self::FrozenConflict => "The last war stopped without a peace.",
            Self::LostProvince => "They took a province from you at the peace table.",
            Self::PreparedCase => "Your ministries have made the case in public.",
            Self::WeaponsProgramme => "They are proven to be working on nuclear weapons.",
            Self::NuclearUse => "They used nuclear weapons. Nobody has forgotten.",
            Self::ClosedStrait => "They stopped ships with a legal right of passage.",
        }
    }
}

/// A recorded reason. It convinces fully for half its life and then fades.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ground {
    pub id: u64,
    pub holder: CountryId,
    pub against: CountryId,
    pub kind: GroundKind,
    /// Country or regional state it is about, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    pub amount: i32,
    pub since: CampaignDay,
    pub until: CampaignDay,
}
impl Ground {
    pub fn strength(&self, day: CampaignDay) -> i32 {
        let life = i64::from(self.until.units().saturating_sub(self.since.units()).max(1));
        let left = i64::from(self.until.units().saturating_sub(day.units()));
        if left * 2 >= life {
            self.amount
        } else {
            (i64::from(self.amount) * (life + 4 * left) / (3 * life)) as i32
        }
    }
}
/// One reason as players and governments read it, recorded or plain to see today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarGround {
    pub kind: GroundKind,
    pub place: Option<String>,
    pub title: String,
    pub strength: i32,
    /// `None` while the cause itself lasts.
    pub until: Option<CampaignDay>,
}
/// What the grounds a government holds do to one particular declaration of war.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WarCase {
    /// The reason that will be given in public.
    pub cited: Option<WarGround>,
    /// Weight of all reasons together, 0 through 60.
    pub weight: i32,
    /// The stated goal follows from the reason given.
    pub covers: bool,
    /// Extra influence on top of the ordinary price of a declaration.
    pub influence: i32,
    /// Added to, or taken from, the infamy of the attack.
    pub infamy: i32,
    pub approval: i32,
    pub elite: i32,
    /// Added to every ally's readiness to march with the attacker.
    pub allies: i32,
    /// Support, in points, that reluctant council members give the attacker.
    pub council: i32,
    /// An assembly has to vote; otherwise the ruler decides alone.
    pub assembly: bool,
}
/// The case a running war was opened with.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WarCause {
    pub kind: Option<GroundKind>,
    pub weight: i32,
    pub covers: bool,
}
/// Weight at which most governments nod.
pub const SOUND_CASE: i32 = 40;
/// Below this a war is called naked aggression.
pub const THIN_CASE: i32 = 20;
pub const HEAVIEST_CASE: i32 = 60;
/// Chance in a hundred, each month of a war fought over forged papers, that the truth
/// comes out, and the infamy it brings.
pub const UNMASKING_CHANCE: i32 = 7;
const UNMASKED_INFAMY: i32 = 8;

impl World {
    pub(crate) fn add_ground(
        &mut self,
        content: &Content,
        holder: &CountryId,
        against: &CountryId,
        kind: GroundKind,
        place: Option<&str>,
        amount: i32,
    ) {
        if holder == against
            || amount <= 0
            || !self.st().nations.contains_key(holder)
            || !self.st().nations.contains_key(against)
        {
            return;
        }
        let day = self.day;
        let same = |g: &Ground| {
            &g.holder == holder
                && &g.against == against
                && g.kind == kind
                && g.place.as_deref() == place
        };
        // The same offence again weighs a little more, not twice as much.
        let before = self
            .th()
            .grounds
            .iter()
            .find(|g| same(g))
            .map_or(0, |g| g.strength(day));
        let amount = (amount.max(before) + amount.min(before) / 3).min(50);
        let id = self.st_mut().allocate();
        let list = &mut self.th_mut().grounds;
        list.retain(|g| !same(g));
        list.push(Ground {
            id,
            holder: holder.clone(),
            against: against.clone(),
            kind,
            place: place.map(Into::into),
            amount,
            since: day,
            until: CampaignDay::new(day.units() + kind.life()),
        });
        if holder == &self.player && before == 0 {
            let title = self.ground_title(content, kind, place);
            let them = name(content, against);
            self.event(
                holder,
                false,
                format!("You now have grounds for war against {them}: {title}."),
            );
        }
    }
    fn ground_title(&self, content: &Content, kind: GroundKind, place: Option<&str>) -> String {
        let label = kind.label();
        let Some(place) = place.filter(|p| !p.is_empty()) else {
            return label.into();
        };
        let place = self.province_name(content, place);
        match kind {
            GroundKind::AllyAttacked => format!("Attack on {place}"),
            GroundKind::Liberation => format!("Occupied land: {place}"),
            GroundKind::ContestedState => format!("Contested state: {place}"),
            _ => format!("{label}: {place}"),
        }
    }
    /// Every ground a government holds against a power today, strongest first.
    pub fn war_grounds(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Vec<WarGround> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        if actor == target || !state.nations.contains_key(target) {
            return vec![];
        }
        let mut found: Vec<WarGround> = vec![];
        let mut add = |kind: GroundKind, place: Option<&str>, strength: i32, until| {
            if strength > 0
                && !found
                    .iter()
                    .any(|g| g.kind == kind && g.place.as_deref() == place)
            {
                found.push(WarGround {
                    kind,
                    place: place.map(Into::into),
                    title: self.ground_title(content, kind, place),
                    strength,
                    until,
                });
            }
        };
        let theatre = &state.theatre;
        for g in &theatre.grounds {
            if &g.holder == actor && &g.against == target {
                add(
                    g.kind,
                    g.place.as_deref(),
                    g.strength(self.day),
                    Some(g.until),
                );
            }
        }
        if let Some(c) = theatre
            .cases
            .iter()
            .find(|c| &c.actor == actor && c.target == target.0 && c.ready <= self.day)
        {
            add(GroundKind::PreparedCase, None, CASE_VALUE, Some(c.expires));
        }
        // Proof the secret service holds, the strongest file first.
        let mut files: Vec<_> = state
            .statecraft
            .espionage
            .cases
            .iter()
            .filter(|c| &c.holder == actor && &c.against == target && c.until > self.day)
            .collect();
        files.sort_by_key(|c| (-c.weight, c.kind));
        for c in files {
            // Papers written to order say exactly what is wanted.
            let (kind, strength) = if c.forged() {
                (GroundKind::ForgedEvidence, c.weight * 2 / 5)
            } else {
                (GroundKind::ExposedOperation, c.weight / 5)
            };
            add(kind, None, strength, Some(c.until));
        }
        // One occupied country is reason enough; ten are not ten times the reason.
        let near = theatre
            .held_by(target)
            .filter(|(_, h)| !h.annexed)
            .filter_map(|(code, _)| {
                let ties = rules
                    .minor(code)
                    .and_then(|m| m.leanings.get(actor))
                    .copied()
                    .unwrap_or(0);
                let v = 8 * interest_in(actor, code).max(i32::from(ties >= 20) * 2);
                (v > 0).then_some((v + 4, code))
            })
            .max();
        if let Some((v, code)) = near {
            add(GroundKind::Liberation, Some(code), v, None);
        }
        let contested = state
            .minors
            .iter()
            .filter_map(|(code, m)| {
                let share = |c: &CountryId| m.influence.get(c).copied().unwrap_or(0);
                let least = share(actor).min(share(target));
                (least >= 25 && self.holder_of(code).is_none())
                    .then_some(((least / 3).min(16), code))
            })
            .max();
        if let Some((v, code)) = contested {
            add(GroundKind::ContestedState, Some(code), v, None);
        }
        if self.council_condemns(target) {
            add(GroundKind::CouncilMandate, None, 25, None);
        }
        for (kind, offence, each) in [
            (
                GroundKind::WeaponsProgramme,
                NuclearOffenceKind::Programme,
                2,
            ),
            (GroundKind::NuclearUse, NuclearOffenceKind::Use, 4),
        ] {
            add(kind, None, each * self.offence_proof(target, offence), None);
        }
        if self.frozen_between(actor, target).is_some() {
            add(GroundKind::FrozenConflict, None, 20, None);
        }
        found.sort_by_key(|g| (-g.strength, g.kind, g.place.clone()));
        found
    }
    /// How several reasons add up: the best in full, the others by half.
    pub(crate) fn ground_weights(grounds: &[WarGround]) -> impl Iterator<Item = i32> {
        grounds
            .iter()
            .enumerate()
            .map(|(i, g)| if i == 0 { g.strength } else { g.strength / 2 })
    }
    /// What a declaration of war for this goal would rest on, and what that changes.
    pub fn war_case(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        goal: WarGoal,
    ) -> WarCase {
        let grounds = self.war_grounds(content, actor, target);
        let weight: i32 = Self::ground_weights(&grounds).sum();
        let weight = weight.min(HEAVIEST_CASE);
        // The strongest reason that supports the goal; failing that, the strongest of all.
        let fitting = grounds.iter().find(|g| g.kind.permits().contains(&goal));
        let covers = fitting.is_some();
        let cited = fitting.or(grounds.first()).cloned();
        let assembly = self
            .governing_regime(content, actor)
            .is_ok_and(|r| r.competitive());
        let mut case = WarCase {
            cited,
            weight,
            covers,
            assembly,
            infamy: -(weight / 4).min(12),
            allies: weight / 5,
            council: weight / 3,
            ..WarCase::default()
        };
        match weight {
            ..THIN_CASE => {
                case.allies = -8;
                if assembly {
                    (case.influence, case.approval) = (15, -5);
                } else {
                    (case.influence, case.approval, case.elite) = (5, -1, -4);
                }
            }
            SOUND_CASE.. => case.approval = if assembly { 3 } else { 2 },
            _ => {}
        }
        if !covers && goal != WarGoal::Humiliate {
            case.infamy += 5;
            case.influence += 5;
            case.allies -= 4;
        }
        case
    }
    /// The case in plain words, for the declaration and its preview.
    pub(crate) fn case_lines(case: &WarCase) -> Vec<String> {
        let mut lines = vec![];
        match &case.cited {
            Some(g) if case.weight >= THIN_CASE => lines.push(format!("Your reason: {}", g.title)),
            Some(g) => lines.push(format!("A thin reason: {}", g.title)),
            None => lines.push("No grounds for war: naked aggression".into()),
        }
        if case
            .cited
            .as_ref()
            .is_some_and(|g| g.kind == GroundKind::ForgedEvidence)
        {
            lines.push(format!(
                "The papers are forged: {UNMASKING_CHANCE}% a month that it comes out during the war, +{UNMASKED_INFAMY} infamy"
            ));
        }
        if !case.covers && case.cited.is_some() {
            lines.push("This goal goes beyond your reason: +5 infamy, +5 influence".into());
        }
        if case.weight < THIN_CASE {
            lines.push(if case.assembly {
                "Parliament has to be won over: +15 influence, −5 approval".into()
            } else {
                "The ruler decides alone, and the inner circle grumbles: +5 influence, −4 elite support".into()
            });
        } else if case.approval > 0 {
            lines.push(format!(
                "{} behind you: +{} approval",
                if case.assembly {
                    "Parliament and the public are"
                } else {
                    "The country is"
                },
                case.approval
            ));
        }
        lines
    }
    /// The case is used up the day the war begins.
    pub(crate) fn go_to_war_with(
        &mut self,
        id: &CountryId,
        target: &CountryId,
        war: u64,
        case: &WarCase,
    ) {
        self.shift_approval(id, case.approval);
        if case.elite != 0 {
            let c = self.countries.get_mut(id).expect("country");
            c.elite_support = (c.elite_support + case.elite).clamp(0, 100);
        }
        self.st_mut()
            .statecraft
            .espionage
            .cases
            .retain(|c| &c.holder != id || &c.against != target);
        let theatre = self.th_mut();
        theatre
            .grounds
            .retain(|g| &g.holder != id || &g.against != target);
        theatre
            .cases
            .retain(|c| &c.actor != id || c.target != target.0);
        theatre.causes.insert(
            war,
            WarCause {
                kind: case.cited.as_ref().map(|g| g.kind),
                weight: case.weight,
                covers: case.covers,
            },
        );
    }
    /// Economic pressure that already amounts to a conflict; travel bans do not.
    pub(crate) fn hard_sanctions(&self, a: &CountryId, b: &CountryId) -> bool {
        let trade = &self.st().trade;
        [(a, b), (b, a)].into_iter().any(|(by, target)| {
            trade
                .case(by, target)
                .is_some_and(|c| c.measures.iter().any(|m| m.heavy()))
        })
    }
    /// A war fought over papers one's own service wrote can lose its reason.
    pub(super) fn unmask_forgeries(&mut self, content: &Content) {
        let wars: Vec<(u64, CountryId, CountryId)> = self
            .st()
            .wars
            .iter()
            .filter(|w| {
                self.th()
                    .causes
                    .get(&w.id)
                    .is_some_and(|c| c.kind == Some(GroundKind::ForgedEvidence))
            })
            .map(|w| (w.id, w.attacker.clone(), w.defender.clone()))
            .collect();
        for (war, attacker, defender) in wars {
            if self.roll(&format!("forgery:{war}"), 100) >= UNMASKING_CHANCE {
                continue;
            }
            let cause = self.th_mut().causes.get_mut(&war).expect("cause");
            *cause = WarCause {
                kind: None,
                weight: 0,
                covers: false,
            };
            self.add_infamy(&attacker, UNMASKED_INFAMY, "Went to war over forged papers");
            self.shift_approval(&attacker, -4);
            let (me, them) = (name(content, &attacker), name(content, &defender));
            self.world_news(
                &[&attacker, &defender],
                &format!("The papers over which {me} attacked {them} turn out to be forged."),
            );
        }
    }
    /// How far a running war of this attacker is understood abroad, 0 through 20.
    pub(crate) fn war_excuse(&self, id: &CountryId) -> i32 {
        self.st()
            .wars
            .iter()
            .filter(|w| &w.attacker == id)
            .filter_map(|w| self.th().causes.get(&w.id))
            .map(|c| c.weight / 3)
            .max()
            .unwrap_or(0)
    }
    /// The victim's friends may answer an attack on their own account.
    pub(crate) fn offend_friends(
        &mut self,
        content: &Content,
        attacker: &CountryId,
        victim: &CountryId,
    ) {
        for friend in self.st().partners(victim, Pact::Alliance) {
            if &friend != attacker {
                self.add_ground(
                    content,
                    &friend,
                    attacker,
                    GroundKind::AllyAttacked,
                    Some(&victim.0),
                    40,
                );
            }
        }
    }
    pub(super) fn grounds_valid(&self, content: &Content) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        let rules = content.strategy.as_ref().expect("rules");
        state.theatre.grounds.iter().all(|g| {
            g.id < state.next_id
                && known(&g.holder)
                && known(&g.against)
                && g.holder != g.against
                && (1..=50).contains(&g.amount)
                && g.since < g.until
                && g.place.as_ref().is_none_or(|p| {
                    known(&CountryId(p.clone()))
                        || rules.minor(p).is_some()
                        || province_profile(p).is_some()
                })
        }) && state
            .theatre
            .causes
            .iter()
            .all(|(w, c)| *w < state.next_id && (0..=HEAVIEST_CASE).contains(&c.weight))
    }
}
