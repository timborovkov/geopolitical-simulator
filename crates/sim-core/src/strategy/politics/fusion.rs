//! Parties that stand together: joint lists for one election, and mergers for good.
//!
//! Closeness follows the authored party positions; odds are authored game values.
use super::views::total;
use super::*;

/// Closeness, 0 to 100, that a joint list needs.
pub const LIST_CLOSENESS: i32 = 65;
/// Closeness, 0 to 100, that a merger needs.
pub const MERGE_CLOSENESS: i32 = 75;
/// Days before the deciding vote during which lists can be agreed.
pub const LIST_DAYS: u32 = 365;
/// Campaign money a merger costs.
pub const MERGE_FUNDS: i32 = 15;

/// Two parties that stand together at the next deciding vote.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JointList {
    /// The larger of the two when the list was agreed.
    pub lead: PartyId,
    pub partner: PartyId,
    pub made: CampaignDay,
}
impl JointList {
    pub fn includes(&self, party: &PartyId) -> bool {
        &self.lead == party || &self.partner == party
    }
    pub fn other(&self, party: &PartyId) -> &PartyId {
        if &self.lead == party {
            &self.partner
        } else {
            &self.lead
        }
    }
}
/// Percent of the smaller party's voters who follow it onto a joint list.
pub fn list_carry(a: &Party, b: &Party) -> i32 {
    (a.closeness(b) + 8).clamp(70, 97)
}
impl World {
    pub fn joint_list(&self, id: &CountryId, party: &PartyId) -> Option<&JointList> {
        self.elections_of(id)?
            .lists
            .iter()
            .find(|l| l.includes(party))
    }
    /// Why a party would or would not stand on one list with another.
    pub fn list_reasons(&self, id: &CountryId, lead: &PartyId, partner: &PartyId) -> Reasons {
        let p = self.polity(id);
        let (Some(a), Some(b)) = (p.party(lead), p.party(partner)) else {
            return vec![];
        };
        let mut t: Reasons = vec![
            ("Stronger together".into(), 30),
            ("Common ground".into(), a.closeness(b) - 70),
        ];
        if b.support < threshold(id) + 20
            && self.ballot_system(id) != BallotSystem::FirstPastThePost
        {
            t.push(("They fear missing the bar".into(), 22));
        }
        if matches!(
            self.ballot_system(id),
            BallotSystem::FirstPastThePost | BallotSystem::TwoRound
        ) {
            t.push(("Split votes lose districts".into(), 12));
        }
        if b.support > a.support {
            t.push(("Would rather lead".into(), -18));
        }
        let c = &self.countries[id];
        if c.coalition.contains(lead) && c.coalition.contains(partner) {
            t.push(("They govern together".into(), 14));
        } else if c.coalition.contains(lead) || c.coalition.contains(partner) {
            t.push(("Government and opposition".into(), -12));
        }
        t.push(("Unity in their own ranks".into(), (b.cohesion - 55) / 4));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn list_odds(&self, id: &CountryId, lead: &PartyId, partner: &PartyId) -> i32 {
        total(&self.list_reasons(id, lead, partner)).clamp(3, 92)
    }
    /// Why a smaller party would or would not dissolve into another.
    pub fn merge_reasons(&self, id: &CountryId, into: &PartyId, from: &PartyId) -> Reasons {
        let p = self.polity(id);
        let (Some(a), Some(b)) = (p.party(into), p.party(from)) else {
            return vec![];
        };
        let mut t: Reasons = vec![
            ("Jobs in a larger party".into(), 22),
            ("Common ground".into(), (a.closeness(b) - 75) * 3 / 2),
            ("Pride in their own name".into(), -b.support / 10),
            (
                "Losing ground".into(),
                ((b.base - b.support) / 4).clamp(0, 15),
            ),
        ];
        if b.support < 60 {
            t.push(("Too small to last".into(), 16));
        }
        let c = &self.countries[id];
        if c.coalition.contains(into) && c.coalition.contains(from) {
            t.push(("They govern together".into(), 10));
        }
        if self.joint_list(id, into).is_some_and(|l| l.includes(from)) {
            t.push(("They stand on one list".into(), 12));
        }
        t.push((
            "Divisions in the larger party".into(),
            (a.cohesion - 55).min(0) / 2,
        ));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn merge_odds(&self, id: &CountryId, into: &PartyId, from: &PartyId) -> i32 {
        total(&self.merge_reasons(id, into, from)).clamp(3, 88)
    }
    fn open_party(&self, id: &CountryId, party: &PartyId) -> Result<&Party, String> {
        if !self.polity(id).regime.competitive() {
            return Err("Parties make their own arrangements only in open elections.".into());
        }
        if *party == self.countries[id].ruling_party {
            return Err("That is your own party.".into());
        }
        self.polity(id)
            .party(party)
            .ok_or_else(|| "There is no such party.".into())
    }
    fn refused(&self, id: &CountryId, key: &str) -> Result<(), String> {
        match self.polity(id).cooldowns.get(key) {
            Some(day) => Err(format!("They said no. Ask again from {}.", spelled(*day))),
            None => Ok(()),
        }
    }
    pub(super) fn list_terms(&self, id: &CountryId, party: &PartyId) -> Result<Quote, String> {
        let other = self.open_party(id, party)?;
        let own = self.own_party(id).ok_or("There is no governing party.")?;
        let e = &self.polity(id).elections;
        if own.closeness(other) < LIST_CLOSENESS {
            return Err("Too little common ground for one list.".into());
        }
        if e.lists.iter().any(|l| l.includes(&own.id)) {
            return Err("You have a partner for the next election already.".into());
        }
        if e.lists.iter().any(|l| l.includes(party)) {
            return Err("They stand on another list.".into());
        }
        if e.formation.is_some() {
            return Err("Parties are still forming a government.".into());
        }
        let day = self
            .deciding_office(id)
            .and_then(|o| e.next(o))
            .ok_or("No vote is due.")?;
        if day.units() > self.day.units() + LIST_DAYS {
            return Err(format!(
                "Lists are agreed in the last year before a vote. It is on {}.",
                spelled(day)
            ));
        }
        self.refused(id, &format!("list:{}", party.0))?;
        let (lead, partner) = if other.support > own.support {
            (other, own)
        } else {
            (own, other)
        };
        let mut lines = vec![
            format!(
                "{}% chance that they agree",
                self.list_odds(id, &own.id, party)
            ),
            format!(
                "{}% of {} voters follow onto the list. The rest stay at home or drift",
                list_carry(lead, partner),
                partner.name
            ),
        ];
        let now = self.projected_with(id, &e.lists);
        let mut lists = e.lists.clone();
        lists.push(JointList {
            lead: lead.id.clone(),
            partner: partner.id.clone(),
            made: self.day,
        });
        let then = self.projected_with(id, &lists);
        let both = |list: &[Bench]| {
            list.iter()
                .filter(|b| b.party == own.id || &b.party == party)
                .map(|b| b.seats)
                .sum::<i32>()
        };
        if !now.is_empty() {
            lines.push(format!(
                "Lower house today: {} seats together instead of {} apart",
                both(&then),
                both(&now)
            ));
        }
        lines.push("If you win, they expect ministries. A refusal lasts eight months".into());
        Ok(Quote {
            influence: 8,
            lines,
            ..Quote::default()
        })
    }
    pub(super) fn merge_terms(
        &self,
        content: &Content,
        id: &CountryId,
        party: &PartyId,
    ) -> Result<Quote, String> {
        let other = self.open_party(id, party)?;
        let own = self.own_party(id).ok_or("There is no governing party.")?;
        let e = &self.polity(id).elections;
        if own.closeness(other) < MERGE_CLOSENESS {
            return Err("Too little common ground for one party.".into());
        }
        if other.support >= own.support {
            return Err("They are larger than you and would not give up their name.".into());
        }
        if e.campaign.is_some() || e.formation.is_some() || e.founding.is_some() {
            return Err("Not while the country is choosing a government.".into());
        }
        self.refused(id, &format!("merge:{}", party.0))?;
        if own.funds < MERGE_FUNDS {
            return Err(format!(
                "A merger costs {} of party money. Raise money first.",
                self.campaign_money(content, id, MERGE_FUNDS)
            ));
        }
        Ok(Quote {
            influence: 18,
            lines: vec![
                format!(
                    "{}% chance that their members agree",
                    self.merge_odds(id, &own.id, party)
                ),
                format!(
                    "Costs {} of party money",
                    self.campaign_money(content, id, MERGE_FUNDS)
                ),
                format!(
                    "+{} of the vote and all their seats. One voter in six walks away",
                    tenths(other.support * 85 / 100)
                ),
                "−10 unity, and the platform moves towards theirs".into(),
                "A refusal lasts a year. A merger is for good".into(),
            ],
            ..Quote::default()
        })
    }
    pub(super) fn propose_list(
        &mut self,
        content: &Content,
        id: &CountryId,
        party: &PartyId,
    ) -> String {
        let own = self.countries[id].ruling_party.clone();
        let name = self.party_name(content, id, party);
        let odds = self.list_odds(id, &own, party);
        if self.roll(&format!("list:{}", party.0), 100) >= odds {
            self.set_politics_cooldown(id, format!("list:{}", party.0), 240);
            return format!("{name} would rather stand alone.");
        }
        self.form_list(id, &own, party);
        format!("You and {name} will stand on one list.")
    }
    pub(super) fn propose_merger(
        &mut self,
        content: &Content,
        id: &CountryId,
        party: &PartyId,
    ) -> String {
        let own = self.countries[id].ruling_party.clone();
        self.own_party_mut(id).funds -= MERGE_FUNDS;
        let name = self.party_name(content, id, party);
        let odds = self.merge_odds(id, &own, party);
        if self.roll(&format!("merge:{}", party.0), 100) >= odds {
            self.set_politics_cooldown(id, format!("merge:{}", party.0), 365);
            return format!("Members of {name} vote against a merger.");
        }
        let coalition = self.countries[id].coalition.clone();
        self.merge_parties(id, &own, party);
        let share = self.house_share(id, &self.countries[id].coalition);
        if !coalition.contains(party) {
            let c = &mut **self.countries.get_mut(id).expect("country");
            c.legislative_support = c.legislative_support.max(share.min(100));
        }
        format!("{name} dissolves into your party.")
    }
    fn form_list(&mut self, id: &CountryId, a: &PartyId, b: &PartyId) {
        let made = self.day;
        let p = self.polity_mut(id);
        let size = |x: &PartyId| p.party(x).map_or(0, |x| x.support);
        let (lead, partner) = if size(b) > size(a) { (b, a) } else { (a, b) };
        p.elections.lists.push(JointList {
            lead: lead.clone(),
            partner: partner.clone(),
            made,
        });
    }
    /// Fold one party into another, with its voters, benches, money and offices.
    pub(super) fn merge_parties(&mut self, id: &CountryId, into: &PartyId, from: &PartyId) {
        let Some(gone) = self.polity(id).party(from).cloned() else {
            return;
        };
        let p = self.polity_mut(id);
        let Some(x) = p.party_mut(into) else { return };
        let blend =
            |a: i32, b: i32| (a * x.support + b * gone.support) / (x.support + gone.support).max(1);
        let (economy, society) = (
            blend(x.economy, gone.economy),
            blend(x.society, gone.society),
        );
        let wing = if gone.economy + gone.society < x.economy + x.society {
            Wing::Reform
        } else {
            Wing::OldGuard
        };
        x.economy = economy;
        x.society = society;
        x.support = (x.support + gone.support * 85 / 100).min(900);
        x.base = (x.base + gone.base * 85 / 100).min(700);
        x.funds = (x.funds + gone.funds).min(MAX_FUNDS);
        x.organisation = (x.organisation + gone.organisation / 12).min(100);
        x.cohesion = (x.cohesion - 10).max(0);
        contests::shift_weight(&mut x.factions, wing, 8);
        for g in gone.speaks_for {
            if x.speaks_for.len() < 4 && !x.speaks_for.contains(&g) {
                x.speaks_for.push(g);
            }
        }
        self.drop_party(id, from, Some(into));
    }
    /// Take a party off the list and hand its benches and offices to an heir, or to nobody.
    pub(super) fn drop_party(&mut self, id: &CountryId, party: &PartyId, heir: Option<&PartyId>) {
        let loose = others(id);
        let p = self.polity_mut(id);
        p.parties.retain(|o| &o.id != party);
        for c in &mut p.chambers {
            chambers::hand_over(c, party, heir.unwrap_or(&loose));
        }
        p.elections.hand_over(party, heir);
        p.elections.forget(party);
        // Parties from the opening list keep an empty place in the older seat table.
        let founded = party.0.contains(":new-");
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.coalition.retain(|x| x != party);
        if founded {
            c.seats.remove(party);
        } else {
            c.seats.insert(party.clone(), 0);
        }
        self.share_seats(id);
    }
    /// Other parties look for partners when a campaign opens.
    pub(super) fn rival_lists(&mut self, content: &Content, id: &CountryId) {
        let ruling = self.countries[id].ruling_party.clone();
        let p = self.polity(id);
        let mut pairs: Vec<(i32, PartyId, PartyId)> = vec![];
        for (i, a) in p.parties.iter().enumerate() {
            for b in &p.parties[i + 1..] {
                if a.id != ruling && b.id != ruling && a.closeness(b) >= 72 {
                    let (a, b) = if b.support > a.support {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    pairs.push((a.closeness(b), a.id.clone(), b.id.clone()));
                }
            }
        }
        pairs.sort_by(|x, y| y.cmp(x));
        for (_, a, b) in pairs {
            let e = &self.polity(id).elections;
            if e.lists.len() >= 2 || e.lists.iter().any(|l| l.includes(&a) || l.includes(&b)) {
                continue;
            }
            // They rarely manage it even when it would help.
            let odds = self.list_odds(id, &a, &b) / 2;
            if self.roll(&format!("rival-list:{}:{}", a.0, b.0), 100) < odds {
                self.form_list(id, &a, &b);
                let (a, b) = (
                    self.party_name(content, id, &a),
                    self.party_name(content, id, &b),
                );
                self.record_politics(id, true, format!("{a} and {b} will stand on one list."));
            }
        }
    }
    /// Monthly: small parties outside government give up and join a close neighbour.
    pub(super) fn small_parties_merge(&mut self, content: &Content, id: &CountryId) {
        let coalition = &self.countries[id].coalition;
        let ruling = &self.countries[id].ruling_party;
        let p = self.polity(id);
        if p.parties.len() <= 3 || p.elections.campaign.is_some() || p.elections.formation.is_some()
        {
            return;
        }
        let pair = p.parties.iter().find_map(|small| {
            if small.support >= 70
                || coalition.contains(&small.id)
                || self.day.units() < small.founded.units() + 720
            {
                return None;
            }
            let heir = p
                .parties
                .iter()
                .filter(|o| o.id != small.id && o.id != *ruling && o.support > small.support)
                .max_by_key(|o| (small.closeness(o), std::cmp::Reverse(&o.id)))?;
            let odds = self.merge_odds(id, &heir.id, &small.id);
            (small.closeness(heir) >= MERGE_CLOSENESS
                && self.roll(&format!("fold:{}", small.id.0), 2500) < odds)
                .then(|| (heir.id.clone(), small.id.clone()))
        });
        if let Some((heir, small)) = pair {
            let (a, b) = (
                self.party_name(content, id, &heir),
                self.party_name(content, id, &small),
            );
            self.merge_parties(id, &heir, &small);
            self.record_politics(id, true, format!("{b} merges into {a}."));
        }
    }
}
