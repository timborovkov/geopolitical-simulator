//! Council business: tabling, lobbying, voting and carrying out what passes.
use super::super::views::name;
use super::council::LOBBY;
use super::*;

impl World {
    pub(super) fn council_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &StatecraftOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let find = |id: u64| {
            self.sc()
                .docket
                .iter()
                .find(|m| m.id == id)
                .ok_or("That motion is no longer on the agenda.")
        };
        match order {
            StatecraftOrder::TableMotion { motion } => {
                self.motion_legal(content, actor, motion)?;
                let vote_on = next_vote(self.day);
                let docket = &self.sc().docket;
                if docket.iter().filter(|m| m.vote_on == vote_on).count() >= DOCKET_SIZE {
                    return Err(format!(
                        "The agenda for {} is full. Table it after that vote.",
                        spelled(vote_on)
                    ));
                }
                if docket.iter().any(|m| m.sponsor.as_ref() == Some(actor)) {
                    return Err("One motion of your own at a time.".into());
                }
                q.influence = if motion.binding() { 25 } else { 18 };
                q.days = Some(vote_on.units() - self.day.units());
                q.lines = self.motion_effects(content, motion);
                let p = self.council_projection(content, &self.draft_motion(actor, motion));
                q.lines
                    .push(format!("Count today: {} for, {} against", p.yes, p.no));
                if !p.vetoes.is_empty() {
                    let names: Vec<_> = p.vetoes.iter().map(|v| name(content, v)).collect();
                    q.lines.push(format!("{} would veto it", and_list(&names)));
                }
                if let Some(t) = motion.target() {
                    q.lines
                        .push(format!("−12 opinion with {}", name(content, t)));
                }
                q.lines
                    .push("+3 prestige if it passes, −2 if it fails".into());
            }
            StatecraftOrder::CastVote { motion, ballot } => {
                let m = find(*motion)?;
                if m.sponsor.as_ref() == Some(actor) && *ballot != Ballot::Yes {
                    return Err("You cannot abandon your own motion.".into());
                }
                if m.ballots.get(actor) == Some(ballot) {
                    return Err("Your delegation already has these instructions.".into());
                }
                q.lines.push(format!(
                    "Your delegation votes: {}",
                    ballot.label().to_lowercase()
                ));
                let permanent = PERMANENT_MEMBERS.contains(&actor.0.as_str());
                if *ballot == Ballot::No && permanent && m.motion.binding() {
                    q.lines.push("Your vote is a veto: the motion fails".into());
                    q.lines
                        .push("−2 prestige, −8 opinion with the sponsor".into());
                }
            }
            StatecraftOrder::Lobby {
                motion,
                voter,
                support,
                favour,
            } => {
                let m = find(*motion)?;
                if voter == &actor.0 {
                    return Err("Give your own delegation its instructions instead.".into());
                }
                if voter == &self.player.0 {
                    return Err("That government makes up its own mind.".into());
                }
                if region_votes(content, voter) == 0
                    && !self.countries.contains_key(&CountryId(voter.clone()))
                {
                    return Err("Unknown delegation.".into());
                }
                let place = self.voter_name(content, voter);
                let word = if *support { "for" } else { "against" };
                if *favour {
                    if self.sc().esteem(actor, &CountryId(voter.clone())).favours == 0 {
                        return Err(format!("{place} owes you no favour."));
                    }
                    q.lines = vec![format!(
                        "Uses one favour; {place} moves {} points {word}",
                        2 * FAVOUR_WEIGHT
                    )];
                } else {
                    if m.lobbied.contains(&(actor.clone(), voter.clone())) {
                        return Err(format!("You have already made your case to {place}."));
                    }
                    q.influence = 8;
                    q.lines = vec![format!("{place} moves {LOBBY} points {word}")];
                }
            }
            _ => return Err("Not a council order.".into()),
        }
        Ok(q)
    }
    pub fn voter_name(&self, content: &Content, voter: &str) -> String {
        let id = CountryId(voter.into());
        if self.countries.contains_key(&id) {
            name(content, &id)
        } else {
            region_name(content, voter)
        }
    }
    /// A motion as it would look on the agenda, for previews.
    pub fn draft_motion(&self, sponsor: &CountryId, motion: &Motion) -> CouncilMotion {
        CouncilMotion {
            id: 0,
            motion: motion.clone(),
            sponsor: Some(sponsor.clone()),
            tabled: self.day,
            vote_on: next_vote(self.day),
            pressure: BTreeMap::new(),
            lobbied: vec![],
            ballots: BTreeMap::new(),
        }
    }
    pub(super) fn apply_council(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &StatecraftOrder,
    ) {
        match order {
            StatecraftOrder::TableMotion { motion } => {
                let mut m = self.draft_motion(id, motion);
                m.id = self.st_mut().allocate();
                let vote_on = m.vote_on;
                self.sc_mut().docket.push(m);
                if let Some(t) = motion.target().cloned() {
                    self.incident(id, &t, "Took the quarrel to the council", -12);
                }
                let text = format!(
                    "{} asks the world council to vote on {}: {}.",
                    name(content, id),
                    spelled(vote_on),
                    motion_text(content, motion)
                );
                let involved: Vec<&CountryId> = motion.target().into_iter().chain([id]).collect();
                if self.player == *id {
                    self.event(id, false, text);
                } else {
                    self.world_news(&involved, &text);
                }
            }
            StatecraftOrder::CastVote { motion, ballot } => {
                let mut title = String::new();
                if let Some(m) = self.sc_mut().docket.iter_mut().find(|m| m.id == *motion) {
                    m.ballots.insert(id.clone(), *ballot);
                    title = motion_text(content, &m.motion);
                }
                self.event(
                    id,
                    false,
                    format!(
                        "Instructions to the delegation on \"{title}\": {}.",
                        ballot.label().to_lowercase()
                    ),
                );
            }
            StatecraftOrder::Lobby {
                motion,
                voter,
                support,
                favour,
            } => {
                let weight = if *favour { 2 * FAVOUR_WEIGHT } else { LOBBY };
                let weight = if *support { weight } else { -weight };
                if *favour {
                    self.spend_favour(id, &CountryId(voter.clone()));
                }
                if let Some(m) = self.sc_mut().docket.iter_mut().find(|m| m.id == *motion) {
                    nudge(
                        m.pressure.entry(voter.clone()).or_insert(0),
                        weight,
                        -80,
                        80,
                    );
                    if !favour {
                        m.lobbied.push((id.clone(), voter.clone()));
                    }
                }
                let place = self.voter_name(content, voter);
                self.event(
                    id,
                    false,
                    format!("{place} hears your case and shifts its position."),
                );
            }
            _ => {}
        }
    }
    /// Keep the agenda alive, hold votes and let resolutions run out.
    pub(super) fn council_day(&mut self, content: &Content) {
        let day = self.day;
        let ended: Vec<Resolution> = self
            .sc()
            .resolutions
            .iter()
            .filter(|r| r.until <= day)
            .cloned()
            .collect();
        self.sc_mut().resolutions.retain(|r| r.until > day);
        for r in ended {
            if r.motion.days() >= 360 {
                let player = self.player.clone();
                self.event(
                    &player,
                    false,
                    format!(
                        "World news: the council resolution \"{}\" expires.",
                        motion_text(content, &r.motion)
                    ),
                );
            }
        }
        // Votes are held the day before the date falls due, so none is ever late.
        let due: Vec<CouncilMotion> = self
            .sc()
            .docket
            .iter()
            .filter(|m| m.vote_on.units() <= day.units() + 1)
            .cloned()
            .collect();
        for m in due {
            self.hold_vote(content, &m);
        }
        // A quiet session still has a question to answer.
        if day.units() % SESSION_DAYS == 30 && self.sc().docket.is_empty() {
            let pick = self.roll("secretariat", 5);
            let regions: Vec<&String> = content
                .strategy
                .as_ref()
                .expect("strategy rules")
                .regions
                .keys()
                .filter(|r| !super::council::aid_donor_region(r))
                .collect();
            let region = regions[self.roll("secretariat:region", regions.len() as i32) as usize];
            let motion = match pick {
                0 => Motion::ClimateCompact,
                1 => Motion::TradeRound,
                2 => Motion::ArmsLimits,
                _ => Motion::AidProgramme {
                    region: region.clone(),
                },
            };
            let anyone = self.countries.keys().next().expect("country").clone();
            if self.motion_legal(content, &anyone, &motion).is_ok() {
                let mut m = self.draft_motion(&anyone, &motion);
                m.sponsor = None;
                m.id = self.st_mut().allocate();
                self.sc_mut().docket.push(m);
            }
        }
    }
    pub(super) fn hold_vote(&mut self, content: &Content, m: &CouncilMotion) {
        self.sc_mut().docket.retain(|x| x.id != m.id);
        if let Motion::Ceasefire { war } = &m.motion
            && self.st().war(*war).is_none()
        {
            return;
        }
        let p = self.council_projection(content, m);
        let day = self.day;
        let voted = |b: Ballot| -> Vec<CountryId> {
            p.delegations
                .iter()
                .filter(|d| d.ballot == b)
                .map(|d| CountryId(d.voter.clone()))
                .filter(|c| self.countries.contains_key(c))
                .collect()
        };
        let (yes, no) = (voted(Ballot::Yes), voted(Ballot::No));
        let list = &mut self.sc_mut().votes;
        list.push(VoteRecord {
            motion: m.motion.clone(),
            sponsor: m.sponsor.clone(),
            day,
            ballots: p
                .delegations
                .iter()
                .map(|d| (d.voter.clone(), d.ballot))
                .collect(),
            yes: p.yes,
            no: p.no,
            abstain: p.abstain,
            vetoes: p.vetoes.clone(),
            passed: p.passes,
        });
        if list.len() > 24 {
            list.remove(0);
        }
        if let Some(s) = &m.sponsor {
            self.nation_mut(s)
                .gain_prestige(if p.passes { 3 } else { -2 });
            for v in &p.vetoes {
                self.nation_mut(v).gain_prestige(-2);
                self.incident(v, s, "Vetoed their motion", -8);
            }
            for y in yes.iter().filter(|y| *y != s) {
                self.st_mut().shift_opinion(y, s, 2);
            }
        }
        if p.passes {
            self.sc_mut().resolutions.push(Resolution {
                motion: m.motion.clone(),
                sponsor: m.sponsor.clone(),
                passed: day,
                until: CampaignDay::new(day.units() + m.motion.days()),
                supporters: yes.clone(),
            });
            self.enact_motion(content, m, &yes, &no);
        }
        let title = motion_text(content, &m.motion);
        let result = if p.passes {
            format!(
                "The world council adopts \"{title}\" by {} to {}.",
                p.yes, p.no
            )
        } else if p.vetoes.is_empty() {
            format!(
                "The world council rejects \"{title}\" by {} to {}.",
                p.no, p.yes
            )
        } else {
            let names: Vec<_> = p.vetoes.iter().map(|v| name(content, v)).collect();
            format!(
                "\"{title}\" falls in the world council: {} to {}, vetoed by {}.",
                p.yes,
                p.no,
                and_list(&names)
            )
        };
        let involved: Vec<&CountryId> = m.motion.target().into_iter().chain(&m.sponsor).collect();
        self.world_news(&involved, &result);
    }
    pub(super) fn enact_motion(
        &mut self,
        content: &Content,
        m: &CouncilMotion,
        yes: &[CountryId],
        no: &[CountryId],
    ) {
        match &m.motion {
            Motion::Condemn { target } => {
                self.nation_mut(target).gain_prestige(-6);
                self.add_infamy(target, 6, "Condemned by the world council");
                for y in yes {
                    self.st_mut().shift_opinion(y, target, -4);
                }
            }
            Motion::Sanctions { target } => {
                self.nation_mut(target).gain_prestige(-4);
                for y in yes {
                    self.st_mut().shift_opinion(y, target, -5);
                }
            }
            Motion::Ceasefire { war } => {
                let Some(w) = self.st().war(*war).cloned() else {
                    return;
                };
                // The council can ask. Governments with reasons to fight on do so, and
                // pay with their name.
                let deaf: Vec<CountryId> = [&w.attacker, &w.defender]
                    .into_iter()
                    .filter(|c| **c != self.player && !self.heeds_the_council(content, &w, c))
                    .cloned()
                    .collect();
                if w.score.abs() < 60 && deaf.is_empty() {
                    self.silence_guns(content, *war, true);
                } else if w.score.abs() < 60 {
                    for c in &deaf {
                        self.add_infamy(c, 5, "Fought on against a council ceasefire");
                    }
                    let names: Vec<String> = deaf.iter().map(|c| name(content, c)).collect();
                    let involved: Vec<&CountryId> =
                        w.attackers.iter().chain(&w.defenders).collect();
                    let text = format!(
                        "The world council demands a ceasefire between {} and {}. {} will not stop.",
                        name(content, &w.attacker),
                        name(content, &w.defender),
                        names.join(" and ")
                    );
                    self.world_news(&involved, &text);
                } else {
                    let leader = if w.score > 0 {
                        &w.attacker
                    } else {
                        &w.defender
                    };
                    self.add_infamy(leader, 12, "Fought on against a council ceasefire");
                }
            }
            Motion::Peacekeepers { state } => {
                if let Some(x) = self.st_mut().minors.get_mut(state) {
                    nudge(&mut x.stability, 20, 0, 100);
                }
            }
            Motion::AidProgramme { region } => {
                let rules = content.strategy.as_ref().expect("strategy rules");
                for d in rules.minors.iter().filter(|d| &d.region == region) {
                    if let Some(x) = self.st_mut().minors.get_mut(&d.code) {
                        nudge(&mut x.stability, 6, 0, 100);
                        if let Some(s) = &m.sponsor
                            && x.sphere.is_none()
                        {
                            x.gain(s, 3);
                        }
                    }
                }
                self.review_spheres(content);
            }
            Motion::ArmsLimits => {
                self.shift_tension(-8);
                for n in no {
                    self.add_infamy(n, 3, "Refused the arms limits");
                }
            }
            Motion::ClimateCompact => {
                for y in yes {
                    self.nation_mut(y).gain_prestige(2);
                }
            }
            Motion::TradeRound => {}
            Motion::NuclearInspection { .. }
            | Motion::TestBanAppeal
            | Motion::DisarmamentConference => self.enact_nuclear_motion(content, &m.motion, yes),
            Motion::Recognition { state } => {
                if let Some(s) = &m.sponsor {
                    if let Some(x) = self.st_mut().minors.get_mut(state) {
                        x.gain(s, 15);
                    }
                    self.add_infamy(s, -4, "Recognised by the world council");
                }
                self.review_spheres(content);
            }
        }
    }
    pub(super) fn council_effects(
        &self,
        id: &CountryId,
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        use EffectKind as E;
        let (mut income, mut mood, mut procurement, mut punished) = (0, 0, 0, 0);
        for r in &self.sc().resolutions {
            let backs = r.supporters.contains(id);
            match &r.motion {
                Motion::Sanctions { target } if target == id => punished -= 35,
                Motion::Sanctions { .. } if backs => income -= 2,
                Motion::AidProgramme { .. } if backs => income -= 2,
                Motion::ClimateCompact if backs => {
                    income -= 3;
                    mood += 1;
                }
                Motion::TradeRound if backs => income += 7,
                Motion::ArmsLimits if backs => procurement -= 15,
                _ => {}
            }
        }
        for (kind, v) in [
            (E::Income, income),
            (E::PublicMood, mood),
            (E::Procurement, procurement),
        ] {
            wanted.push(("World council resolutions", kind, v));
        }
        wanted.push(("World council sanctions", E::Income, punished));
    }
    /// Peacekeepers on the ground make an intervention a much worse bet.
    pub(in crate::strategy) fn peacekept(&self, code: &str) -> bool {
        self.sc()
            .resolutions
            .iter()
            .any(|r| matches!(&r.motion, Motion::Peacekeepers { state } if state == code))
    }
}
