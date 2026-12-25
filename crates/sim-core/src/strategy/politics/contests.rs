//! Systems without open elections: congresses, councils and votes with known results.
use super::views::{lower, total};
use super::*;

/// Days before a gathering during which its outcome can be prepared.
pub const GATHERING_DAYS: u32 = 180;

political_enum!(
    /// How strictly the guardians pick who may stand.
    Vetting { Strict => "Strict", Selective => "Selective", Lenient => "Lenient" }
);
political_enum!(
    /// The result the interior ministry will announce.
    Script { Modest => "A believable win", Solid => "A handsome win", Unanimous => "A unanimous nation" }
);
/// Preparations for the next congress, council or arranged vote.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Gathering {
    /// The wing promised the vacant seats.
    pub elevated: Option<Wing>,
    pub vetting: Option<Vetting>,
    pub script: Option<Script>,
}
impl Script {
    /// Announced turnout and support, in percent.
    pub fn figures(self) -> (i32, i32) {
        [(71, 66), (88, 87), (99, 99)][self as usize]
    }
}
/// What the decisive meeting is called.
pub fn gathering_name(regime: &Regime) -> &'static str {
    match regime {
        Regime::AbsoluteMonarchy => "Family council",
        Regime::Theocracy => "Clerical council",
        Regime::Military => "Council rotation",
        Regime::Personalist => "Review of the inner circle",
        _ => "Party congress",
    }
}
/// Figures and benches of one arranged vote, ready to publish.
struct Announcement {
    office: ElectedOffice,
    turnout: i32,
    votes: Vec<(PartyId, i32)>,
    before: Vec<Bench>,
    after: Vec<Bench>,
    winner: PartyId,
}
impl World {
    /// Whether voters here choose between vetted but rival candidates.
    pub fn vetted_vote(&self, id: &CountryId) -> bool {
        self.politics_of(id).is_some_and(|p| {
            p.regime == Regime::Theocracy && p.parties.iter().filter(|x| x.base >= 80).count() > 1
        })
    }
    /// Whether the ruler names the members of the assembly, so that nobody votes at all.
    pub fn appointed_house(&self, id: &CountryId) -> bool {
        self.politics_of(id).is_some_and(|p| {
            !p.regime.competitive() && p.law(LawCategory::Ballot) == Statute::NoBallot
        })
    }
    /// A new term of an appointed assembly: a favour to hand out, not an election.
    fn renew_appointments(&mut self, id: &CountryId, office: ElectedOffice) {
        let upper = office == ElectedOffice::Upper;
        // A consultative assembly takes the place of a lower house.
        let Some(house) = (self.polity(id).chambers.iter())
            .find(|c| (c.kind == ChamberKind::Upper) == upper)
            .map(|c| c.name.clone())
        else {
            return;
        };
        let why = "Appointments to the assembly";
        self.group_remember(id, MemoryTopic::Loyalty, 2, 540, why);
        self.record_politics(
            id,
            false,
            format!("{house}: the ruler appoints the members for a new term."),
        );
    }
    /// Chance that the ruler leaves the decisive meeting still in charge.
    pub fn circle_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let mut t: Reasons = vec![
            ("The ruler sets the agenda".into(), 74),
            ("Loyalty".into(), (p.loyalty - 50) / 2),
            ("Legitimacy".into(), (p.legitimacy - 50) / 3),
            ("Succession".into(), (p.succession - 50) / 5),
        ];
        if let Some(x) = self.own_party(id) {
            for f in &x.factions {
                t.push((
                    wing_name(&p.regime, f.wing).into(),
                    f.weight * (f.mood - 50) / 60,
                ));
            }
            let largest = x.factions.iter().map(|f| f.weight).max().unwrap_or(0);
            t.push(("One wing too strong".into(), -(largest - 55).max(0) / 2));
        }
        if p.elections
            .gathering
            .as_ref()
            .is_some_and(|g| g.elevated.is_some())
        {
            t.push(("Seats promised in advance".into(), 8));
        }
        if p.unrest >= 40 {
            t.push(("Trouble in the streets".into(), -(p.unrest - 30) / 4));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn circle_odds(&self, id: &CountryId) -> i32 {
        total(&self.circle_reasons(id)).clamp(10, 98)
    }
    pub(super) fn hold_gathering(
        &mut self,
        content: &Content,
        id: &CountryId,
        office: ElectedOffice,
    ) {
        if office == ElectedOffice::Circle {
            self.hold_circle(id);
        } else if self.appointed_house(id) {
            self.renew_appointments(id, office);
        } else if self.vetted_vote(id) {
            self.hold_vetted_vote(content, id, office);
        } else {
            self.hold_scripted_vote(content, id, office);
        }
        if let Some(g) = &mut self.polity_mut(id).elections.gathering {
            if office == ElectedOffice::Circle {
                g.elevated = None;
            } else {
                g.vetting = None;
                g.script = None;
            }
        }
    }
    fn hold_circle(&mut self, id: &CountryId) {
        let odds = self.circle_odds(id);
        let regime = self.polity(id).regime.clone();
        let name = gathering_name(&regime);
        let promised = self
            .polity(id)
            .elections
            .gathering
            .as_ref()
            .and_then(|g| g.elevated);
        let survives = self.roll(&format!("circle:{}", id.0), 100) < odds;
        // With nobody promoted on purpose, the best-placed wing helps itself.
        let grows = promised.unwrap_or_else(|| {
            self.own_party(id).map_or(Wing::Centre, |x| {
                x.factions
                    .iter()
                    .max_by_key(|f| {
                        (
                            f.weight + self.roll(&format!("seats:{}", f.leader), 24),
                            f.wing,
                        )
                    })
                    .map_or(Wing::Centre, |f| f.wing)
            })
        });
        let party = self.own_party_mut(id);
        shift_weight(&mut party.factions, grows, 9);
        for f in &mut party.factions {
            f.mood = (f.mood + if f.wing == grows { 14 } else { -5 }).clamp(0, 100);
        }
        party.cohesion = (party.cohesion + if survives { 8 } else { -10 }).clamp(0, 100);
        let wing = lower(wing_name(&regime, grows));
        if survives {
            self.group_remember(id, MemoryTopic::Legitimacy, 4, 540, name);
            self.group_remember(id, MemoryTopic::Loyalty, 5, 540, name);
            self.record_politics(
                id,
                true,
                format!("{name}: the leadership is confirmed. The {wing} gain seats."),
            );
        } else {
            self.group_remember(id, MemoryTopic::Loyalty, -8, 540, "Defied in the council");
            // The older rules replace leaders who have lost the elite.
            let c = &mut **self.countries.get_mut(id).expect("country");
            c.elite_support = c.elite_support.min(35);
            self.record_politics(
                id,
                true,
                format!("{name}: the {wing} turn on the leader. A successor is being chosen."),
            );
        }
    }
    /// What a vetting line does: percent of the rivals' vote left, turnout, legitimacy.
    pub fn vetting_effects(vetting: Vetting) -> (i32, i32, i32) {
        match vetting {
            Vetting::Strict => (38, 46, -7),
            Vetting::Selective => (84, 64, 1),
            Vetting::Lenient => (108, 76, 6),
        }
    }
    fn hold_vetted_vote(&mut self, content: &Content, id: &CountryId, office: ElectedOffice) {
        let vetting = self
            .polity(id)
            .elections
            .gathering
            .as_ref()
            .and_then(|g| g.vetting)
            .unwrap_or(Vetting::Selective);
        let ruling = self.countries[id].ruling_party.clone();
        let (left, turnout, mood) = Self::vetting_effects(vetting);
        let mut votes: Vec<(PartyId, i32)> = self
            .national_vote(id)
            .into_iter()
            .map(|(p, v)| {
                let luck = 95 + self.roll(&format!("vetted:{}:{}", office as u8, p.0), 11);
                let v = if p == ruling { v } else { v * left / 100 };
                (p, v * luck / 100)
            })
            .collect();
        let sum: i32 = votes.iter().map(|(_, v)| v).sum();
        for (_, v) in &mut votes {
            *v = *v * 900 / sum.max(1);
        }
        votes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let winner = votes[0].0.clone();
        let (mut before, mut after) = (vec![], vec![]);
        if office == ElectedOffice::Lower
            && let Some(i) = self
                .polity(id)
                .chambers
                .iter()
                .position(|c| c.kind == ChamberKind::Lower)
        {
            let house = &self.polity(id).chambers[i];
            before = house.benches.clone();
            let mut list: Vec<(PartyId, i64)> = votes
                .iter()
                .map(|(p, v)| (p.clone(), i64::from(*v)))
                .collect();
            list.push((others(id), 100));
            after = chambers::benches(house.seats, &list);
            self.polity_mut(id).chambers[i].benches = after.clone();
            self.share_seats(id);
        }
        if office == ElectedOffice::Presidency {
            self.polity_mut(id).elections.president = Some(winner.clone());
        }
        self.group_remember(id, MemoryTopic::Legitimacy, mood, 720, "The vetted vote");
        if vetting == Vetting::Strict {
            let why = "Candidates struck off";
            self.group_remember(id, MemoryTopic::Unrest, 9, 365, why);
            self.group_remember(id, MemoryTopic::Group(GroupKind::Civic), -12, 540, why);
        }
        if winner != ruling {
            self.group_remember(id, MemoryTopic::Loyalty, -6, 540, "Outsiders win the vote");
        }
        self.announce(
            content,
            id,
            Announcement {
                office,
                turnout,
                votes,
                before,
                after,
                winner,
            },
        );
    }
    fn hold_scripted_vote(&mut self, content: &Content, id: &CountryId, office: ElectedOffice) {
        let script = self
            .polity(id)
            .elections
            .gathering
            .as_ref()
            .and_then(|g| g.script)
            .unwrap_or(Script::Solid);
        let (turnout, share) = script.figures();
        let winner = self.countries[id].ruling_party.clone();
        let (authority, loyalty, unrest) = self.script_effects(id, script);
        for (topic, amount, reason) in [
            (MemoryTopic::Legitimacy, authority, "The official result"),
            (MemoryTopic::Loyalty, loyalty, "The official result"),
            (MemoryTopic::Unrest, unrest, "Numbers nobody believes"),
        ] {
            self.group_remember(id, topic, amount, 540, reason);
        }
        // Where hardly anyone supports the government, an announced victory is an insult.
        let anger = (30 - self.countries[id].approval).max(0) * 2
            + (self.polity(id).unrest - 45).max(0)
            - self.polity(id).loyalty / 4;
        if self.roll(&format!("stolen:{}", id.0), 100) < anger {
            let why = "A stolen election";
            self.group_remember(id, MemoryTopic::Unrest, 24, 365, why);
            self.group_remember(id, MemoryTopic::Legitimacy, -14, 720, why);
            self.group_remember(id, MemoryTopic::Loyalty, -10, 540, why);
            let text = "Crowds fill the squares and reject the official result.";
            self.record_politics(id, true, text.into());
        }
        let benches = self
            .polity(id)
            .chambers
            .first()
            .map_or(vec![], |c| c.benches.clone());
        self.announce(
            content,
            id,
            Announcement {
                office,
                turnout,
                votes: vec![(winner.clone(), share * 10)],
                before: benches.clone(),
                after: benches,
                winner,
            },
        );
    }
    /// Legitimacy, loyalty and unrest that follow an announced result.
    pub fn script_effects(&self, id: &CountryId, script: Script) -> (i32, i32, i32) {
        let p = self.polity(id);
        // The angrier the country and the freer the press, the louder the laughter.
        let doubt = p.unrest / 10
            + (55 - self.countries[id].approval).max(0) / 5
            + if p.law(LawCategory::Speech) == Statute::StatePress {
                0
            } else {
                3
            };
        match script {
            Script::Modest => (3, -4, 0),
            Script::Solid => (2 - doubt / 2, 2, doubt / 2),
            Script::Unanimous => (-doubt, 7, doubt),
        }
    }
    fn announce(&mut self, content: &Content, id: &CountryId, a: Announcement) {
        let day = self.day;
        self.publish_result(
            content,
            id,
            ElectionResult {
                day,
                office: a.office,
                turnout: a.turnout,
                votes: a.votes,
                before: a.before,
                after: a.after,
                regions: vec![],
                exit_poll: vec![],
                winner: a.winner,
                decider: None,
                trusted: false,
            },
        );
    }
}
/// Give a wing more seats at the expense of the others.
pub(super) fn shift_weight(factions: &mut [Faction], wing: Wing, by: i32) {
    let mut gained = 0;
    for f in factions.iter_mut().filter(|f| f.wing != wing) {
        let take = (by / 2).min(f.weight - 5).max(0);
        f.weight -= take;
        gained += take;
    }
    if let Some(f) = factions.iter_mut().find(|f| f.wing == wing) {
        f.weight += gained;
    }
}
