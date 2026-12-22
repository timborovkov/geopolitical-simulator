//! Blocs: lasting groupings with a leader, cohesion and a charter that deepens.
use super::super::views::name;
use super::*;

/// Opening blocs are numbered far above anything a campaign allocates.
pub(super) const OPENING_BLOC_ID: u64 = 1 << 40;
/// Cohesion a summit adds, and cohesion needed for a second principle.
const SUMMIT: i32 = 12;
pub const SECOND_PRINCIPLE_AT: i32 = 65;
/// A summit is not a monthly habit.
const SUMMIT_DAYS: u32 = 180;

simple_enum!(BlocKind { Security => "Security", Economic => "Economic", Ideological => "Ideological" });
simple_enum!(BlocPrinciple {
    CommonDefence => "Common defence",
    SharedIntelligence => "Shared intelligence",
    CustomsUnion => "Customs union",
    CommonFund => "Common fund",
    OpenGovernment => "Open government",
    Sovereignty => "Sovereignty and non-interference",
});
impl BlocPrinciple {
    pub fn kind(self) -> BlocKind {
        match self {
            Self::CommonDefence | Self::SharedIntelligence => BlocKind::Security,
            Self::CustomsUnion | Self::CommonFund => BlocKind::Economic,
            Self::OpenGovernment | Self::Sovereignty => BlocKind::Ideological,
        }
    }
    pub fn text(self, level: i32) -> String {
        match self {
            Self::CommonDefence => format!(
                "+{}% combat strength{}",
                2 * level,
                if level >= 2 {
                    "; members defend one another"
                } else {
                    "; from level 2 members defend one another"
                }
            ),
            Self::SharedIntelligence => format!("+{}% covert security", 5 * level),
            Self::CustomsUnion => format!("+0.{:02}% of GDP a year", 3 * level),
            Self::CommonFund => format!(
                "+0.{:02}% of GDP a year for poorer members, paid by the richest",
                4 * level
            ),
            Self::OpenGovernment => format!(
                "+0.{:02} influence a day; elected governments only",
                3 * level
            ),
            Self::Sovereignty => format!(
                "Members are {} points harder to pressure in a crisis",
                5 * level
            ),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PowerBloc {
    pub id: u64,
    pub name: String,
    pub kind: BlocKind,
    pub leader: CountryId,
    pub members: Vec<CountryId>,
    pub cohesion: i32,
    pub principles: Vec<BlocPrinciple>,
    /// Depth of the charter, 1 through 3.
    pub level: i32,
    /// Progress towards the next level, 0 through 99.
    pub progress: i32,
    pub founded: CampaignDay,
    pub last_summit: Option<CampaignDay>,
}
impl PowerBloc {
    pub fn has(&self, principle: BlocPrinciple) -> bool {
        self.principles.contains(&principle)
    }
}
/// Two opening blocs were founded for one part of the world. Outsiders are unwelcome
/// there and see little point in joining unless the friendship is exceptional.
pub(super) fn outside_founding_circle(bloc: &PowerBloc, id: &CountryId) -> bool {
    let circle: &[&str] = match bloc.name.as_str() {
        "European Common Area" => &["DEU", "FRA", "GBR"],
        "Southern Sovereignty Forum" => &[
            "BRA", "CHN", "CUB", "IND", "IRN", "MMR", "PRK", "SAU", "ZAF",
        ],
        _ => return false,
    };
    !circle.contains(&id.0.as_str())
}
/// Authored groupings that suit the opening alliances and temperaments.
pub(super) fn opening_blocs(content: &Content) -> Vec<PowerBloc> {
    let founded = content.start_day().unwrap_or(CampaignDay::new(0));
    [
        (
            "Atlantic Security Compact",
            "USA",
            &["DEU", "FRA", "GBR", "USA"][..],
            BlocPrinciple::CommonDefence,
            2,
            72,
        ),
        (
            "European Common Area",
            "DEU",
            &["DEU", "FRA", "GBR"][..],
            BlocPrinciple::CustomsUnion,
            2,
            66,
        ),
        (
            "Continental Security Dialogue",
            "CHN",
            &["CHN", "RUS"][..],
            BlocPrinciple::SharedIntelligence,
            1,
            45,
        ),
        (
            "Southern Sovereignty Forum",
            "IND",
            &["CUB", "IND", "IRN", "ZAF"][..],
            BlocPrinciple::Sovereignty,
            1,
            42,
        ),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, (_, _, members, ..))| {
        members
            .iter()
            .all(|m| content.country(&CountryId((*m).into())).is_some())
    })
    .map(
        |(i, (title, leader, members, principle, level, cohesion))| PowerBloc {
            id: OPENING_BLOC_ID + i as u64,
            name: title.into(),
            kind: principle.kind(),
            leader: CountryId(leader.into()),
            members: members.iter().map(|m| CountryId((*m).into())).collect(),
            cohesion,
            principles: vec![principle],
            level,
            progress: 0,
            founded,
            last_summit: None,
        },
    )
    .collect()
}

impl World {
    pub(super) fn bloc_effects(
        &self,
        content: &Content,
        id: &CountryId,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        use EffectKind as E;
        for b in self.sc().blocs_of(id) {
            let source = match b.kind {
                BlocKind::Security => "Security bloc",
                BlocKind::Economic => "Economic bloc",
                BlocKind::Ideological => "Ideological bloc",
            };
            for p in &b.principles {
                let l = b.level;
                match p {
                    BlocPrinciple::CommonDefence => wanted.push((source, E::Combat, 2 * l)),
                    BlocPrinciple::SharedIntelligence => wanted.push((source, E::Covert, 5 * l)),
                    BlocPrinciple::CustomsUnion => wanted.push((source, E::Income, 3 * l)),
                    BlocPrinciple::CommonFund => {
                        let rich = b
                            .members
                            .iter()
                            .max_by_key(|m| super::super::views::gdp(content, m));
                        let v = if rich == Some(id) { -2 * l } else { 4 * l };
                        wanted.push((source, E::Income, v));
                    }
                    BlocPrinciple::OpenGovernment => {
                        wanted.push((source, E::InfluenceGain, 3 * l));
                    }
                    BlocPrinciple::Sovereignty => {}
                }
            }
            if &b.leader == id {
                wanted.push((source, E::EnvoyEffect, 3 * b.members.len() as i32));
            }
        }
        // Two entries of one kind from one source would overwrite each other.
        let mut merged: Vec<(&'static str, EffectKind, i32)> = vec![];
        for (s, k, v) in wanted.drain(..) {
            match merged.iter_mut().find(|m| m.0 == s && m.1 == k) {
                Some(m) => m.2 += v,
                None => merged.push((s, k, v)),
            }
        }
        *wanted = merged;
    }
    /// Reasons a member would welcome, or keep out, a candidate.
    pub fn bloc_welcome(&self, content: &Content, bloc: &PowerBloc, id: &CountryId) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("The door is not open to everyone", -14);
        if outside_founding_circle(bloc, id) {
            a.add("Outside the circle this bloc was founded for", -30);
        }
        a.add(
            format!("Opinion of {}", name(content, &bloc.leader)),
            state.opinion(id, &bloc.leader) / 2,
        );
        let others: Vec<i32> = bloc
            .members
            .iter()
            .filter(|m| *m != &bloc.leader)
            .map(|m| state.opinion(id, m))
            .collect();
        if !others.is_empty() {
            a.add(
                "Opinion of the other members",
                others.iter().sum::<i32>() / others.len() as i32 / 3,
            );
        }
        a.add("The candidate's infamy", -(self.infamy(id) - 10).max(0) / 2);
        if state.statecraft.is_rival(&bloc.leader, id)
            || state.statecraft.is_rival(id, &bloc.leader)
        {
            a.add("Rival of the leader", -40);
        }
        a.add("Cohesion of the bloc", (bloc.cohesion - 50) / 5);
        a
    }
    /// Reasons a government would accept an invitation.
    pub fn bloc_appeal(&self, content: &Content, bloc: &PowerBloc, id: &CountryId) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("Loss of a free hand", -30);
        if outside_founding_circle(bloc, id) {
            a.add("The bloc was founded for others", -20);
        }
        a.add(
            format!("Opinion of {}", name(content, &bloc.leader)),
            state.opinion(id, &bloc.leader) / 2,
        );
        a.add(
            format!("Trust in {}", name(content, &bloc.leader)),
            self.trust(id, &bloc.leader) / 6,
        );
        a.add(
            "What the charter offers",
            4 * bloc.level + 2 * bloc.principles.len() as i32,
        );
        a.add("Size of the bloc", 2 * (bloc.members.len() as i32).min(4));
        a.add(
            "The leader's infamy",
            -(self.infamy(&bloc.leader) - 10).max(0) / 2,
        );
        a
    }
    pub(super) fn bloc_join_legal(
        &self,
        content: &Content,
        id: &CountryId,
        bloc: u64,
    ) -> Result<(), String> {
        let s = self.sc();
        let b = s.bloc(bloc).ok_or("That bloc no longer exists.")?;
        let who = if id == &self.player {
            "You".to_string()
        } else {
            name(content, id)
        };
        if b.members.contains(id) {
            return Err(format!("Already a member of the {}.", b.name));
        }
        if let Some(other) = s.blocs_of(id).find(|x| x.kind == b.kind) {
            return Err(format!(
                "{who} already belong to the {}; one {} bloc at a time.",
                other.name,
                b.kind.label().to_lowercase()
            ));
        }
        if b.has(BlocPrinciple::OpenGovernment) && !self.is_competitive(content, id) {
            return Err("Its charter admits elected governments only.".into());
        }
        if b.members.iter().any(|m| self.st().at_war(id, m)) {
            return Err("At war with one of its members.".into());
        }
        if self.st().nations[id]
            .overlord
            .as_ref()
            .is_some_and(|o| !b.members.contains(o))
        {
            return Err("A client joins only the blocs of its patron.".into());
        }
        Ok(())
    }
    pub(super) fn bloc_lines(&self, content: &Content, bloc: u64) -> Vec<String> {
        let Some(b) = self.sc().bloc(bloc) else {
            return vec![];
        };
        let mut lines = vec![format!(
            "{} bloc led by {}",
            b.kind.label(),
            name(content, &b.leader)
        )];
        lines.extend(
            b.principles
                .iter()
                .map(|p| format!("{}: {}", p.label(), p.text(b.level))),
        );
        lines.push("Relations with members settle 5 points warmer".into());
        lines
    }
    pub(super) fn bloc_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let find = |id: u64| {
            self.sc()
                .bloc(id)
                .ok_or_else(|| "That bloc no longer exists.".to_string())
        };
        let led = |id: u64| {
            let b = find(id)?;
            if &b.leader == actor {
                Ok(b)
            } else {
                Err(format!("Only {} can do this.", name(content, &b.leader)))
            }
        };
        match order {
            StatecraftOrder::FoundBloc {
                name: title,
                principle,
                partner,
            } => {
                let them = self.other_power(content, actor, partner)?;
                let kind = principle.kind();
                let title = title.trim();
                if !(3..=40).contains(&title.chars().count()) || title.chars().any(char::is_control)
                {
                    return Err("Give the bloc a name of 3 to 40 letters.".into());
                }
                if self.sc().blocs.iter().any(|b| b.name == title) {
                    return Err("A bloc of that name already exists.".into());
                }
                for id in [actor, partner] {
                    if let Some(b) = self.sc().blocs_of(id).find(|b| b.kind == kind) {
                        return Err(format!(
                            "{} already belongs to the {}.",
                            name(content, id),
                            b.name
                        ));
                    }
                    if self.st().nations[id].overlord.is_some() {
                        return Err("Client states cannot found blocs.".into());
                    }
                    if *principle == BlocPrinciple::OpenGovernment
                        && !self.is_competitive(content, id)
                    {
                        return Err(format!(
                            "{} holds no contested elections.",
                            name(content, id)
                        ));
                    }
                }
                if partner == &self.player {
                    return Err(format!("{them} would rather be asked in person."));
                }
                q.influence = 45;
                q.lines = vec![
                    format!("Founding members: you and {them}"),
                    format!("{}: {}", principle.label(), principle.text(1)),
                    "You lead it: +3% envoy effectiveness per member".into(),
                    "Cohesion follows how well the members get along".into(),
                ];
                let draft = PowerBloc {
                    id: 0,
                    name: title.into(),
                    kind,
                    leader: actor.clone(),
                    members: vec![actor.clone(), partner.clone()],
                    cohesion: 50,
                    principles: vec![*principle],
                    level: 1,
                    progress: 0,
                    founded: self.day,
                    last_summit: None,
                };
                q.acceptance = Some(self.bloc_appeal(content, &draft, partner));
            }
            StatecraftOrder::InviteToBloc { bloc, target } => {
                let b = led(*bloc)?;
                let them = self.other_power(content, actor, target)?;
                self.bloc_join_legal(content, target, *bloc)?;
                if let Some(day) = self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.cooldown_until)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "{them} will hear nothing new until {}.",
                        spelled(day)
                    ));
                }
                q.influence = 15;
                q.lines = vec![format!("{them} joins the {}", b.name)];
                if target != &self.player {
                    q.acceptance = Some(self.bloc_appeal(content, b, target));
                }
            }
            StatecraftOrder::JoinBloc { bloc } => {
                let b = find(*bloc)?;
                self.bloc_join_legal(content, actor, *bloc)?;
                q.influence = 20;
                q.lines = self.bloc_lines(content, *bloc);
                q.acceptance = Some(self.bloc_welcome(content, b, actor));
            }
            StatecraftOrder::LeaveBloc { bloc } => {
                let b = find(*bloc)?;
                if !b.members.contains(actor) {
                    return Err(format!("You are not a member of the {}.", b.name));
                }
                q.influence = 10;
                q.lines = vec![
                    "−10 trust and −8 opinion with every member".into(),
                    if &b.leader == actor {
                        "Leadership passes to the strongest remaining member".into()
                    } else {
                        "−12 cohesion for those who stay".into()
                    },
                ];
            }
            StatecraftOrder::ExpelFromBloc { bloc, target } => {
                let b = led(*bloc)?;
                if target == actor || !b.members.contains(target) {
                    return Err("Choose another member.".into());
                }
                let them = name(content, target);
                let grounds = self.infamy(target) >= WARY_AT
                    || self.st().opinion(actor, target) < 0
                    || self.st().wars.iter().any(|w| &w.attacker == target);
                if !grounds {
                    return Err(format!(
                        "No grounds: {them} is neither infamous, hostile nor an aggressor."
                    ));
                }
                q.influence = 20;
                q.lines = vec![
                    format!("{them} leaves the {}", b.name),
                    format!("−20 opinion with {them}"),
                    "+6 cohesion".into(),
                ];
            }
            StatecraftOrder::HostSummit { bloc } => {
                let b = led(*bloc)?;
                if let Some(next) = b
                    .last_summit
                    .map(|d| CampaignDay::new(d.units() + SUMMIT_DAYS))
                    .filter(|d| *d > self.day)
                {
                    return Err(format!(
                        "The next summit can be held from {}.",
                        spelled(next)
                    ));
                }
                q.influence = 18;
                q.lines = vec![
                    format!("+{SUMMIT} cohesion (now {})", b.cohesion),
                    "+3 opinion with every member".into(),
                ];
            }
            StatecraftOrder::AdoptPrinciple { bloc, principle } => {
                let b = led(*bloc)?;
                if b.principles.len() >= 2 {
                    return Err("The charter already holds two principles.".into());
                }
                if b.has(*principle) || principle.kind() != b.kind {
                    return Err(format!(
                        "A bloc of this kind cannot adopt {}.",
                        principle.label().to_lowercase()
                    ));
                }
                if b.cohesion < SECOND_PRINCIPLE_AT {
                    return Err(format!(
                        "A second principle needs {SECOND_PRINCIPLE_AT} cohesion; the bloc has {}.",
                        b.cohesion
                    ));
                }
                if *principle == BlocPrinciple::OpenGovernment
                    && b.members.iter().any(|m| !self.is_competitive(content, m))
                {
                    return Err("Not every member holds contested elections.".into());
                }
                q.influence = 50;
                q.lines = vec![
                    format!("{}: {}", principle.label(), principle.text(b.level)),
                    "−15 cohesion while members adjust".into(),
                ];
            }
            _ => return Err("Not a bloc order.".into()),
        }
        Ok(q)
    }
    pub(super) fn enter_bloc(&mut self, content: &Content, id: &CountryId, bloc: u64) {
        if self.bloc_join_legal(content, id, bloc).is_err() {
            self.event(id, false, "Events have overtaken the invitation.");
            return;
        }
        let Some(b) = self.sc_mut().blocs.iter_mut().find(|b| b.id == bloc) else {
            return;
        };
        b.members.push(id.clone());
        b.members.sort();
        b.cohesion = (b.cohesion - 4).max(0);
        let (title, members) = (b.name.clone(), b.members.clone());
        for m in members.iter().filter(|m| *m != id) {
            self.st_mut().shift_opinion(id, m, 5);
        }
        let who = name(content, id);
        self.world_news(&[id], &format!("{who} joins the {title}."));
    }
    fn leave_bloc(&mut self, id: &CountryId, bloc: u64) {
        let Some(index) = self.sc().blocs.iter().position(|b| b.id == bloc) else {
            return;
        };
        let mut b = self.sc_mut().blocs.remove(index);
        b.members.retain(|m| m != id);
        if &b.leader == id
            && let Some(next) = b.members.iter().max_by_key(|m| {
                (
                    self.nation(m).total_force() + self.nation(m).prestige,
                    (*m).clone(),
                )
            })
        {
            b.leader = next.clone();
        }
        if b.members.len() >= 2 {
            self.sc_mut().blocs.insert(index, b);
        } else {
            let last: Vec<&CountryId> = b.members.iter().collect();
            self.world_news(&last, &format!("The {} is dissolved.", b.name));
        }
    }
    pub(super) fn apply_bloc(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
        quote: &Quote,
    ) {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let player = self.player.clone();
        let day = self.day;
        let title = |w: &Self, b: u64| w.sc().bloc(b).map_or(String::new(), |b| b.name.clone());
        match order {
            StatecraftOrder::FoundBloc {
                name: called,
                principle,
                partner,
            } => {
                let them = name(content, partner);
                if refused {
                    self.event(id, false, format!("{them} will not found a bloc with you."));
                    return;
                }
                let mut members = vec![id.clone(), partner.clone()];
                members.sort();
                let state = self.st_mut();
                let bloc = state.allocate();
                state.statecraft.blocs.push(PowerBloc {
                    id: bloc,
                    name: called.trim().into(),
                    kind: principle.kind(),
                    leader: id.clone(),
                    members,
                    cohesion: 50,
                    principles: vec![*principle],
                    level: 1,
                    progress: 0,
                    founded: day,
                    last_summit: None,
                });
                let me = name(content, id);
                self.world_news(
                    &[id, partner],
                    &format!("{me} and {them} found the {}.", called.trim()),
                );
            }
            StatecraftOrder::InviteToBloc { bloc, target } => {
                let them = name(content, target);
                let called = title(self, *bloc);
                self.set_cooldown(id, target, 90);
                if target == &player {
                    let expires = CampaignDay::new(day.units() + OFFER_DAYS);
                    let state = self.st_mut();
                    let offer = state.allocate();
                    state.statecraft.offers.push(StatecraftOffer {
                        id: offer,
                        from: id.clone(),
                        kind: StatecraftOfferKind::JoinBloc { bloc: *bloc },
                        expires,
                    });
                    let me = name(content, id);
                    self.event(id, false, format!("Invitation sent to {them}."));
                    self.event(
                        target,
                        true,
                        format!("{me} invites you to join the {called}."),
                    );
                } else if refused {
                    self.event(id, false, format!("{them} declines to join the {called}."));
                } else {
                    self.event(id, false, format!("{them} accepts your invitation."));
                    self.enter_bloc(content, target, *bloc);
                }
            }
            StatecraftOrder::JoinBloc { bloc } => {
                if refused {
                    let called = title(self, *bloc);
                    self.event(
                        id,
                        false,
                        format!("The {called} turns down your application."),
                    );
                } else {
                    self.enter_bloc(content, id, *bloc);
                }
            }
            StatecraftOrder::LeaveBloc { bloc } => {
                let Some(b) = self.sc().bloc(*bloc).cloned() else {
                    return;
                };
                for m in b.members.iter().filter(|m| *m != id) {
                    self.shift_trust(m, id, -10);
                    self.incident(id, m, "Walked out of the bloc", -8);
                }
                if let Some(x) = self.sc_mut().blocs.iter_mut().find(|x| x.id == *bloc) {
                    x.cohesion = (x.cohesion - 12).max(0);
                }
                let who = name(content, id);
                self.world_news(&[id], &format!("{who} leaves the {}.", b.name));
                self.leave_bloc(id, *bloc);
            }
            StatecraftOrder::ExpelFromBloc { bloc, target } => {
                let called = title(self, *bloc);
                self.incident(id, target, "Expelled them from the bloc", -20);
                if let Some(x) = self.sc_mut().blocs.iter_mut().find(|x| x.id == *bloc) {
                    nudge(&mut x.cohesion, 6, 0, 100);
                }
                self.leave_bloc(target, *bloc);
                let them = name(content, target);
                self.world_news(&[id, target], &format!("The {called} expels {them}."));
            }
            StatecraftOrder::HostSummit { bloc } => {
                let mut members = vec![];
                if let Some(x) = self.sc_mut().blocs.iter_mut().find(|x| x.id == *bloc) {
                    nudge(&mut x.cohesion, SUMMIT, 0, 100);
                    x.last_summit = Some(day);
                    members = x.members.clone();
                }
                for m in members.iter().filter(|m| *m != id) {
                    self.st_mut().shift_opinion(id, m, 3);
                }
                let called = title(self, *bloc);
                self.event(id, false, format!("The {called} meets at your invitation."));
            }
            StatecraftOrder::AdoptPrinciple { bloc, principle } => {
                if let Some(x) = self.sc_mut().blocs.iter_mut().find(|x| x.id == *bloc) {
                    x.principles.push(*principle);
                    x.principles.sort();
                    nudge(&mut x.cohesion, -15, 0, 100);
                }
                let called = title(self, *bloc);
                self.world_news(
                    &[id],
                    &format!(
                        "The {called} writes {} into its charter.",
                        principle.label().to_lowercase()
                    ),
                );
            }
            _ => {}
        }
    }
    /// Where cohesion is heading, with reasons.
    pub fn bloc_cohesion_parts(&self, content: &Content, b: &PowerBloc) -> Vec<(String, i32)> {
        let mut pairs = vec![];
        for (i, x) in b.members.iter().enumerate() {
            for y in &b.members[i + 1..] {
                pairs.push(self.st().opinion(x, y));
            }
        }
        let mood = pairs.iter().sum::<i32>() / (pairs.len() as i32).max(1);
        let open = b
            .members
            .iter()
            .filter(|m| self.is_competitive(content, m))
            .count();
        let mixed = open != 0 && open != b.members.len();
        let mut parts = vec![
            ("Founding purpose".to_string(), 24),
            ("How members get along".into(), mood * 3 / 5),
            (
                "Many voices at one table".into(),
                -4 * (b.members.len() as i32 - 3).max(0),
            ),
            (
                "Standing of the leader".into(),
                (self.nation(&b.leader).prestige - 40) / 4,
            ),
            ("The leader's infamy".into(), -self.infamy(&b.leader) / 4),
        ];
        if mixed {
            parts.push(("Different political systems".into(), -8));
        }
        parts.retain(|p| p.1 != 0);
        parts
    }
    /// Monthly drift, deeper charters and quiet collapses.
    pub(super) fn step_blocs(&mut self, content: &Content) {
        let mut fallen = vec![];
        let mut deeper = vec![];
        for b in self.sc().blocs.clone() {
            let goal: i32 = self
                .bloc_cohesion_parts(content, &b)
                .iter()
                .map(|p| p.1)
                .sum::<i32>()
                .clamp(0, 95);
            let at_war = b
                .members
                .iter()
                .any(|x| b.members.iter().any(|y| self.st().at_war(x, y)));
            let Some(x) = self.sc_mut().blocs.iter_mut().find(|x| x.id == b.id) else {
                continue;
            };
            x.cohesion += (goal - x.cohesion).signum() * if goal < x.cohesion { 1 } else { 2 };
            x.cohesion = x.cohesion.clamp(0, 100);
            if at_war {
                x.cohesion = (x.cohesion - 10).max(0);
            }
            if x.level < 3 {
                // About four years at good cohesion.
                x.progress += (x.cohesion - 35).max(0) / 20;
                if x.progress >= 100 {
                    x.progress = 0;
                    x.level += 1;
                    deeper.push((x.name.clone(), x.level, x.members.clone()));
                }
            }
            if x.cohesion < 12 {
                fallen.push((x.id, x.name.clone(), x.members.clone()));
            }
        }
        for (title, level, members) in deeper {
            let m: Vec<&CountryId> = members.iter().collect();
            self.world_news(
                &m,
                &format!("The {title} deepens its charter to level {level}."),
            );
        }
        for (id, title, members) in fallen {
            self.sc_mut().blocs.retain(|b| b.id != id);
            let m: Vec<&CountryId> = members.iter().collect();
            self.world_news(&m, &format!("The {title} falls apart."));
        }
    }
}
