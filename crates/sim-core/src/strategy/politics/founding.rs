//! New parties by choice: a government that starts its own, a wing that walks out,
//! licensed parties in closed systems and the ones that meet in secret.
//!
//! Odds, prices and followers are authored game values. Names come from the same
//! neutral list as every other party born in play.
use super::party_data::NEW_NAMES;
use super::views::{lower, total};
use super::*;

political_enum!(
    /// Where a new party stands. The order matches the lists of names.
    PartyCourse {
        Left => "Left", Centre => "Liberal centre", Right => "Traditional right",
        Green => "Green", Protest => "Against the establishment",
    }
);
political_enum!(
    /// Whether the state lets a party work in the open.
    PartyStanding { Open => "Legal", Loyal => "Licensed", Underground => "Underground" }
);
/// Colours a founder can choose from.
pub const PARTY_COLORS: [&str; 8] = [
    "Red", "Orange", "Gold", "Green", "Teal", "Blue", "Violet", "Rose",
];
/// Days between the call to found a party and its first congress.
pub const FOUNDING_DAYS: u32 = 14;
/// Days before the same government can found another party.
pub const FOUNDING_REST_DAYS: u32 = 1825;
/// Campaign money a founding congress costs.
pub const FOUNDING_FUNDS: i32 = 20;

/// A party called into being but not yet constituted.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FoundingPlan {
    pub day: CampaignDay,
    /// The wing that walks out with the leader; `None` takes the whole government along.
    pub with: Option<Wing>,
    pub course: PartyCourse,
    pub name: u8,
    pub color: u8,
}
impl PartyCourse {
    /// Economy and society on the two axes parties are placed on.
    pub fn position(self) -> (i32, i32) {
        [(-50, -15), (10, -20), (25, 60), (-15, -55), (-10, 25)][self as usize]
    }
    pub(super) fn speaks_for(self) -> Vec<GroupKind> {
        match self {
            Self::Left => vec![GroupKind::Labour, GroupKind::Farmers],
            Self::Centre => vec![GroupKind::Professionals, GroupKind::Business],
            Self::Right => vec![GroupKind::Faith, GroupKind::Security],
            Self::Green => vec![GroupKind::Civic, GroupKind::Professionals],
            Self::Protest => vec![GroupKind::Civic, GroupKind::Labour],
        }
    }
    /// The course closest to a point on the two axes.
    pub(super) fn nearest(economy: i32, society: i32) -> Self {
        Self::ALL[..4]
            .iter()
            .copied()
            .min_by_key(|c| {
                let (a, b) = c.position();
                ((a - economy).abs() + (b - society).abs(), *c)
            })
            .unwrap_or(Self::Centre)
    }
}
impl World {
    /// Free names for a new party of this course, with the number an order refers to.
    pub fn founding_names(&self, id: &CountryId, course: PartyCourse) -> Vec<(u8, &'static str)> {
        let Some(p) = self.politics_of(id) else {
            return vec![];
        };
        NEW_NAMES[course as usize]
            .iter()
            .enumerate()
            .filter(|(_, n)| p.parties.iter().all(|x| x.name != **n))
            .map(|(i, n)| (i as u8, *n))
            .collect()
    }
    /// Where the new party would stand: two thirds the new course, one third the old party.
    fn founding_position(&self, id: &CountryId, course: PartyCourse) -> (i32, i32) {
        let (a, b) = course.position();
        self.own_party(id).map_or((a, b), |x| {
            ((x.economy + 2 * a) / 3, (x.society + 2 * b) / 3)
        })
    }
    /// Why a wing would or would not follow you into a new party.
    pub fn founding_reasons(
        &self,
        id: &CountryId,
        with: Option<Wing>,
        course: PartyCourse,
        wing: Wing,
    ) -> Reasons {
        let Some(x) = self.own_party(id) else {
            return vec![];
        };
        let mood = x.faction(wing).mood;
        let mut t: Reasons = match with {
            None => vec![
                ("They serve in your government".into(), 46),
                ("Mood of the wing".into(), (mood - 50) / 2),
            ],
            Some(w) if w == wing => vec![
                ("They want to leave with you".into(), 82),
                ("Satisfied with life here".into(), -(mood - 55).max(0) / 2),
            ],
            Some(_) => vec![("No interest in the cause".into(), 14)],
        };
        t.push((
            "Your standing in the country".into(),
            (self.countries[id].approval - 54) / 2,
        ));
        let (a, b) = self.founding_position(id, course);
        let gap = ((a - x.economy).abs() + (b - x.society).abs()) / 2;
        t.push(("Distance from the old platform".into(), -gap / 2));
        t.push((
            "The old party is falling apart".into(),
            (50 - x.cohesion).max(0) / 2,
        ));
        t.push((
            "Loyal to a united party".into(),
            -(x.cohesion - 60).max(0) / 2,
        ));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn founding_odds(
        &self,
        id: &CountryId,
        with: Option<Wing>,
        course: PartyCourse,
        wing: Wing,
    ) -> i32 {
        total(&self.founding_reasons(id, with, course, wing)).clamp(3, 95)
    }
    /// Percent of the old party that would come along on an average day.
    pub fn founding_share(&self, id: &CountryId, with: Option<Wing>, course: PartyCourse) -> i32 {
        let Some(x) = self.own_party(id) else {
            return 0;
        };
        x.factions
            .iter()
            .map(|f| {
                let odds = self.founding_odds(id, with, course, f.wing);
                f.weight * (85 * odds + 15 * (100 - odds)) / 100
            })
            .sum::<i32>()
            / 100
    }
    pub(super) fn found_terms(
        &self,
        content: &Content,
        id: &CountryId,
        with: Option<Wing>,
        course: PartyCourse,
        name: u8,
        color: u8,
    ) -> Result<Quote, String> {
        let p = self.polity(id);
        if p.regime == Regime::AbsoluteMonarchy {
            return Err(
                "Parties are banned under the crown. Change the system of rule first.".into(),
            );
        }
        let elected = p.regime.competitive();
        if !elected && with.is_some() {
            return Err("Under this government, founding a rival party leads to prison.".into());
        }
        if p.elections.founding.is_some() {
            return Err("A founding congress is already called.".into());
        }
        if let Some(day) = p.cooldowns.get("found") {
            return Err(format!(
                "You founded a party recently. You can found another from {}.",
                spelled(*day)
            ));
        }
        if p.parties.len() >= MAX_PARTIES {
            return Err("There is no room for another party. Merge with one first.".into());
        }
        if !self
            .founding_names(id, course)
            .iter()
            .any(|(i, _)| *i == name)
        {
            return Err("That name is taken.".into());
        }
        if usize::from(color) >= PARTY_COLORS.len() {
            return Err("There is no such colour.".into());
        }
        if p.parties.iter().any(|x| x.color == Some(color)) {
            return Err("Another party already uses that colour.".into());
        }
        let mut q = Quote {
            influence: 20,
            ..Quote::default()
        };
        if !elected {
            q.lines = vec![
                "A licensed party: it may stand for election but may not challenge the government"
                    .into(),
                "+5 legitimacy for two years, −6 loyalty for a year".into(),
                "About 6.0% of the public backs it. If voting is ever free, it is ready".into(),
            ];
            return Ok(q);
        }
        if p.elections.campaign.is_some() || p.elections.formation.is_some() {
            return Err("Not while the country is choosing a government.".into());
        }
        if p.elections.challenge.is_some() {
            return Err("Answer the challenge to the chair first.".into());
        }
        if p.upheaval.is_some() || p.transition.is_some() {
            return Err("The state itself is in question. Settle that first.".into());
        }
        let x = self.own_party(id).ok_or("There is no governing party.")?;
        if x.funds < FOUNDING_FUNDS {
            return Err(format!(
                "A founding congress costs {} of party money and there is {}.",
                self.campaign_money(content, id, FOUNDING_FUNDS),
                self.campaign_money(content, id, x.funds)
            ));
        }
        q.influence = if with.is_some() { 25 } else { 40 };
        let share = self.founding_share(id, with, course);
        let house = self.house_share(id, std::slice::from_ref(&x.id)) * share / 100;
        q.lines = vec![
            format!(
                "Costs {} of party money. The congress meets in {FOUNDING_DAYS} days",
                self.campaign_money(content, id, FOUNDING_FUNDS)
            ),
            match with {
                Some(w) => format!(
                    "{}% chance that the {} follow you",
                    self.founding_odds(id, with, course, w),
                    lower(wing_name(&p.regime, w))
                ),
                None => format!(
                    "Chance to follow you: {}",
                    Wing::ALL
                        .iter()
                        .map(|w| format!(
                            "{} {}%",
                            lower(wing_name(&p.regime, *w)),
                            self.founding_odds(id, None, course, *w)
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            },
            format!(
                "Likely start: {} of the vote and {house}% of the lower house",
                tenths(x.support * share * 92 / 10_000)
            ),
            "The old party goes into opposition, and bills under way fall".into(),
            "Regional governments stay with the old party until the regions vote".into(),
            "−6 legitimacy for a year. Your promises and years in office come with you".into(),
        ];
        if self.deciding_office(id) == Some(ElectedOffice::Lower) {
            q.lines.push(format!(
                "Without a majority the country votes in {SNAP_DAYS} days"
            ));
        }
        Ok(q)
    }
    /// Give the order. In closed systems the ministry stamps the papers at once.
    pub(super) fn call_founding(&mut self, id: &CountryId, plan: FoundingPlan) -> String {
        self.set_politics_cooldown(id, "found".into(), FOUNDING_REST_DAYS);
        if self.polity(id).regime.competitive() {
            self.own_party_mut(id).funds -= FOUNDING_FUNDS;
            let name = NEW_NAMES[plan.course as usize][usize::from(plan.name)];
            self.polity_mut(id).elections.founding = Some(plan);
            return format!("Invitations are sent to the founding congress of {name}.");
        }
        let party = self.name_party(id, &plan, 60);
        self.seat_licensed(id, &party, 6);
        self.group_remember(id, MemoryTopic::Legitimacy, 5, 730, "A licensed party");
        self.group_remember(id, MemoryTopic::Loyalty, -6, 365, "A licensed party");
        let x = self.polity_mut(id).party_mut(&party).expect("new party");
        x.standing = PartyStanding::Loyal;
        format!("{} receives its licence and thanks the government.", x.name)
    }
    fn name_party(&mut self, id: &CountryId, plan: &FoundingPlan, support: i32) -> PartyId {
        let style = plan.course as usize;
        let position = self.founding_position(id, plan.course);
        let party = self.found_party(id, style, position, support, plan.course.speaks_for());
        let free = self
            .founding_names(id, plan.course)
            .iter()
            .any(|(i, _)| *i == plan.name);
        let x = self.polity_mut(id).party_mut(&party).expect("new party");
        if free {
            x.name = NEW_NAMES[style][usize::from(plan.name)].into();
            (x.economy, x.society) = position;
        }
        x.color = Some(plan.color);
        party
    }
    /// A few seats for a party the government allows, taken from the independents first.
    fn seat_licensed(&mut self, id: &CountryId, party: &PartyId, percent: i32) {
        let ruling = self.countries[id].ruling_party.clone();
        let loose = others(id);
        let p = self.polity_mut(id);
        for c in &mut p.chambers {
            if c.kind != ChamberKind::Lower {
                continue;
            }
            let want = c.seats * percent / 100;
            let from = if c.seats_of(&loose) > want {
                &loose
            } else {
                &ruling
            };
            chambers::cross_floor(c, from, party, want);
        }
        chambers::sort_benches(&mut p.chambers);
        self.share_seats(id);
    }
    /// The founding congress: wings decide, benches move, and the government changes its name.
    pub(super) fn hold_founding(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> Result<(), String> {
        let due = |p: &FoundingPlan| p.day <= self.day;
        if !self.polity(id).elections.founding.as_ref().is_some_and(due) {
            return Ok(());
        }
        let plan = self.polity_mut(id).elections.founding.take().expect("plan");
        let p = self.polity(id);
        if !p.regime.competitive()
            || p.elections.campaign.is_some()
            || p.elections.formation.is_some()
            || p.upheaval.is_some()
            || p.parties.len() > MAX_PARTIES
        {
            self.record_politics(id, true, "Events overtake the founding congress.".into());
            return Ok(());
        }
        let old = self.own_party(id).expect("governing party").clone();
        let mut share = 0;
        let mut joined = vec![];
        for f in &old.factions {
            let odds = self.founding_odds(id, plan.with, plan.course, f.wing);
            let yes = self.roll(&format!("follow:{}:{}", id.0, f.wing as u8), 100) < odds;
            share += f.weight * if yes { 85 } else { 15 };
            if yes {
                joined.push(f.wing);
            }
        }
        let share = share / 100;
        let support = (old.support * share * 92 / 10_000).max(12);
        let new = self.name_party(id, &plan, support);
        let day = self.day;
        let p = self.polity_mut(id);
        {
            let x = p.party_mut(&new).expect("new party");
            x.base = (old.base * share * 92 / 10_000).max(12);
            x.organisation = (18 + old.organisation * share / 160).min(80);
            x.funds = old.funds * share / 100;
            x.pledges.clone_from(&old.pledges);
            for f in &mut x.factions {
                f.mood = if joined.contains(&f.wing) { 66 } else { 46 };
            }
            if let Some(w) = plan.with {
                contests::shift_weight(&mut x.factions, w, 20);
                x.chair.clone_from(&old.faction(w).leader);
            } else {
                x.chair.clone_from(&old.chair);
            }
            x.speaks_for.extend(old.speaks_for.iter().copied());
            x.speaks_for.sort_unstable();
            x.speaks_for.dedup();
            x.speaks_for.truncate(3);
        }
        {
            let x = p.party_mut(&old.id).expect("old party");
            x.support = (x.support * (100 - share) / 100).max(4);
            x.base = (x.base * (100 - share) / 100).max(4);
            x.organisation = (x.organisation - share / 5).max(10);
            x.funds -= old.funds * share / 100;
            x.pledges.clear();
            x.chair = invented(id, &format!("{}:left:{}", old.id.0, day.units()));
            x.chair_since = day;
            x.cohesion = (x.cohesion + 6).min(100);
        }
        for c in &mut p.chambers {
            let leave = c.seats_of(&old.id) * share / 100;
            chambers::cross_floor(c, &old.id, &new, leave);
        }
        chambers::sort_benches(&mut p.chambers);
        if p.elections.president.as_ref() == Some(&old.id) {
            p.elections.president = Some(new.clone());
        }
        p.elections
            .lists
            .retain(|l| l.lead != old.id && l.partner != old.id);
        self.share_seats(id);
        // Friends of the new party keep their ministries.
        let partners: Vec<PartyId> = {
            let p = self.polity(id);
            let me = p.party(&new).expect("new party");
            self.countries[id]
                .coalition
                .iter()
                .filter(|o| **o != old.id)
                .filter(|o| p.party(o).is_some_and(|o| me.closeness(o) >= 65))
                .cloned()
                .collect()
        };
        let mut coalition = vec![new.clone()];
        coalition.extend(partners);
        let house = self.house_share(id, &coalition);
        let majority = self.has_majority(id, &coalition);
        let name = self.party_name(content, id, &new);
        let c = &mut **self.countries.get_mut(id).expect("country");
        let next = c
            .government_number
            .checked_add(1)
            .ok_or("Government identity exhausted")?;
        c.ruling_party = new.clone();
        c.coalition = coalition;
        c.legislative_support = house;
        c.confidence_crises = 0;
        c.government_number = next;
        c.replace_generated_executive(
            content,
            format!("{name} cabinet {next}"),
            ExecutiveBodyKind::Cabinet,
            Some(new.clone()),
            None,
            day,
        )?;
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            -6,
            365,
            "Voters did not choose this party",
        );
        self.record_politics(
            id,
            true,
            format!(
                "{name} is founded. {share}% of {} comes along and the rest goes into opposition.",
                old.name
            ),
        );
        if self.deciding_office(id) == Some(ElectedOffice::Lower) && !majority {
            self.call_vote(id, SNAP_DAYS);
        }
        self.sync_electoral_mandate(content, id);
        self.sync_executive_identity(content, id)
    }

    // ---- Closed systems --------------------------------------------------------------

    /// Monthly: people who may not form a party form one anyway.
    pub(super) fn underground_monthly(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let anger = (48 - p.legitimacy).max(0) / 8 + (p.unrest - 22).max(0) / 10;
        let hidden: Vec<PartyId> = p
            .parties
            .iter()
            .filter(|x| x.standing == PartyStanding::Underground)
            .map(|x| x.id.clone())
            .collect();
        for party in &hidden {
            let x = self.polity_mut(id).party_mut(party).expect("listed party");
            x.base = (x.base + anger * 2 - 3).clamp(4, 260);
            if x.base <= 4 && x.support < 12 {
                let name = x.name.clone();
                self.drop_party(id, party, None);
                self.record_politics(id, false, format!("{name} stops meeting."));
            }
        }
        let room = self.polity(id).parties.len() < MAX_PARTIES;
        if hidden.is_empty() && room && self.roll(&format!("cell:{}", id.0), 1000) < 3 + 7 * anger {
            let style = [1, 4, 0][self.roll(&format!("cell-style:{}", id.0), 3) as usize];
            let course = PartyCourse::ALL[style];
            let support = 20 + 6 * anger;
            let party =
                self.found_party(id, style, course.position(), support, course.speaks_for());
            let x = self.polity_mut(id).party_mut(&party).expect("new party");
            x.standing = PartyStanding::Underground;
            let text = format!("Leaflets signed {} appear. The party is illegal.", x.name);
            self.record_politics(id, true, text);
        }
    }
    /// After a change of regime every party learns where it stands.
    pub(super) fn review_standing(&mut self, id: &CountryId) {
        let ruling = self.countries[id].ruling_party.clone();
        let regime = self.polity(id).regime.clone();
        let p = self.polity_mut(id);
        for x in &mut p.parties {
            x.standing = if regime.competitive() || x.id == ruling {
                PartyStanding::Open
            } else if regime == Regime::Theocracy || x.standing == PartyStanding::Loyal {
                PartyStanding::Loyal
            } else {
                PartyStanding::Underground
            };
        }
        let banned: Vec<PartyId> = p
            .parties
            .iter()
            .filter(|x| x.standing == PartyStanding::Underground)
            .map(|x| x.id.clone())
            .collect();
        if banned.is_empty() {
            return;
        }
        let loose = others(id);
        for c in &mut p.chambers {
            for party in &banned {
                chambers::hand_over(c, party, &loose);
            }
        }
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.coalition.retain(|x| !banned.contains(x));
        self.share_seats(id);
    }
    fn hidden_party(&self, id: &CountryId, party: &PartyId) -> Result<&Party, String> {
        self.polity(id)
            .party(party)
            .filter(|x| x.standing == PartyStanding::Underground)
            .ok_or_else(|| "There is no such party underground.".into())
    }
    pub(super) fn licence_terms(&self, id: &CountryId, party: &PartyId) -> Result<Quote, String> {
        let x = self.hidden_party(id, party)?;
        if self.polity(id).regime == Regime::AbsoluteMonarchy {
            return Err("The crown licenses no parties. Change the system of rule first.".into());
        }
        Ok(Quote {
            influence: 12,
            lines: vec![
                "+7 legitimacy for two years, −8 unrest for a year".into(),
                "−8 loyalty for a year: the circle sees weakness".into(),
                format!(
                    "{} works in the open and keeps {} of the public",
                    x.name,
                    tenths(x.support)
                ),
            ],
            ..Quote::default()
        })
    }
    pub(super) fn raid_terms(&self, id: &CountryId, party: &PartyId) -> Result<Quote, String> {
        let x = self.hidden_party(id, party)?;
        if let Some(day) = self.polity(id).cooldowns.get("raid") {
            return Err(format!(
                "Police are still working through the evidence from the last raid. Raid again from {}.",
                spelled(*day)
            ));
        }
        Ok(Quote {
            influence: 8,
            lines: vec![
                if x.support < 40 {
                    format!("{} is broken up", x.name)
                } else {
                    format!("Support falls from {} to half", tenths(x.support))
                },
                "+7 unrest for eight months, −3 legitimacy for a year".into(),
                "−8 mood among civic movements".into(),
            ],
            ..Quote::default()
        })
    }
    pub(super) fn license(&mut self, id: &CountryId, party: &PartyId) -> String {
        self.seat_licensed(id, party, 5);
        for (topic, amount, days) in [
            (MemoryTopic::Legitimacy, 7, 730),
            (MemoryTopic::Unrest, -8, 365),
            (MemoryTopic::Loyalty, -8, 365),
        ] {
            self.group_remember(id, topic, amount, days, "A banned party is licensed");
        }
        let x = self.polity_mut(id).party_mut(party).expect("listed party");
        x.standing = PartyStanding::Loyal;
        format!("{} may now work openly as a legal party.", x.name)
    }
    pub(super) fn raid(&mut self, id: &CountryId, party: &PartyId) -> String {
        self.set_politics_cooldown(id, "raid".into(), 180);
        let why = "Party members arrested";
        for (topic, amount, days) in [
            (MemoryTopic::Unrest, 7, 240),
            (MemoryTopic::Legitimacy, -3, 365),
            (MemoryTopic::Group(GroupKind::Civic), -8, 365),
        ] {
            self.group_remember(id, topic, amount, days, why);
        }
        let x = self.polity_mut(id).party_mut(party).expect("listed party");
        let name = x.name.clone();
        if x.support < 40 {
            self.drop_party(id, party, None);
            return format!("Police break up {name}.");
        }
        x.support /= 2;
        x.base /= 2;
        format!("Police raid {name}, but other members continue to meet.")
    }
}
