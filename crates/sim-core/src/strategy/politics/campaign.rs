//! Campaigns, opinion polls and the dishonest ways to win.
use super::views::{lower, total};
use super::*;

pub(super) const MAX_POLLS: usize = 72;
/// The furthest a campaign can carry a party, in tenths of a percent.
const MOMENTUM: i32 = 70;
/// The furthest a party can be carried in one region, in tenths of a percent.
const GROUND: i32 = 60;
pub const ADVERT_FUNDS: i32 = 20;

political_enum!(
    /// What a campaign is about.
    Issue {
        Economy => "Jobs and prices", Services => "Health and schools", Order => "Law and order",
        Nation => "Our place in the world", Honesty => "Honest government",
        Change => "Time for a change",
    }
);
political_enum!(Tone { Positive => "Positive", Attack => "Attack" });
political_enum!(
    /// How the chair handles the televised debate.
    DebateStance { Steady => "Stay calm", Bold => "Go on the attack", Skip => "Stay away" }
);
political_enum!(
    /// Dishonest ways to win, mildest first.
    FraudMethod {
        StateMedia => "Lean on state media", BuyVotes => "Buy votes",
        BarRivals => "Disqualify rivals", StuffBallots => "Stuff ballot boxes",
        FalsifyCount => "Falsify the count",
    }
);
political_enum!(DisputeAnswer { Rerun => "Hold the vote again", Defy => "Defy the court" });
/// Invented polling houses.
pub const HOUSES: [&str; 3] = ["Meridian Research", "Public Pulse", "National Barometer"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElectionCampaign {
    pub offices: Vec<ElectedOffice>,
    pub day: CampaignDay,
    pub opened: CampaignDay,
    pub teams: Vec<Team>,
    /// Day of the televised debate and who won it.
    pub debate: Option<(CampaignDay, PartyId)>,
    pub fraud: Vec<FraudMethod>,
    pub observers: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Team {
    pub party: PartyId,
    pub issue: Issue,
    pub tone: Tone,
    /// Tenths of a percent won or lost nationally since the campaign began.
    pub momentum: i32,
    /// The same by region.
    pub ground: Vec<i32>,
}
impl ElectionCampaign {
    pub fn team(&self, party: &PartyId) -> Option<&Team> {
        self.teams.iter().find(|t| &t.party == party)
    }
}
impl FraudMethod {
    /// Tenths of a percent added to the governing party.
    pub fn gain(self) -> i32 {
        [12, 20, 28, 38, 65][self as usize]
    }
    /// Percent chance of being caught under an average commission.
    pub fn risk(self) -> i32 {
        [12, 28, 38, 48, 66][self as usize]
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::StateMedia => "State television covers only the governing party.",
            Self::BuyVotes => "Food parcels are handed out together with party leaflets.",
            Self::BarRivals => "Officials reject opposition candidates over errors in their forms.",
            Self::StuffBallots => "Some polling stations report more votes than registered voters.",
            Self::FalsifyCount => "The result is decided before the votes are counted.",
        }
    }
}
impl World {
    /// How much voters care about an issue today, 0 to 100.
    pub fn salience(&self, id: &CountryId, issue: Issue) -> i32 {
        let p = self.polity(id);
        let c = &self.countries[id];
        let war = self.st().wars_of(id).next().is_some();
        match issue {
            Issue::Economy => 45 + (60 - self.household_mood(id, "workers")).clamp(-20, 40),
            Issue::Services => 38 + (58 - self.household_mood(id, "vulnerable")).clamp(-20, 40),
            Issue::Order => 20 + p.unrest,
            Issue::Nation => {
                12 + self.st().tension / 3
                    + self.nation(id).exhaustion / 3
                    + if war { 30 } else { 0 }
            }
            Issue::Honesty => {
                18 + p.elections.dispute.as_ref().map_or(0, |_| 40)
                    + (50 - p.legitimacy).max(0)
                    + (55 - p.elections.commission).max(0) / 3
            }
            Issue::Change => 16 + self.years_in_power(id) * 6 + (52 - c.approval).max(0),
        }
        .clamp(5, 95)
    }
    fn household_mood(&self, id: &CountryId, name: &str) -> i32 {
        let c = &self.countries[id];
        c.households
            .iter()
            .find(|h| h.id == name)
            .map_or(c.approval, |h| h.approval)
    }
    /// How convincing a party is on an issue. Fifty is neither good nor bad.
    pub fn issue_reasons(&self, id: &CountryId, party: &PartyId, issue: Issue) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let Some(x) = p.party(party) else {
            return vec![];
        };
        let governs = &c.ruling_party == party;
        let sign = if governs { 1 } else { -1 };
        let mut t: Reasons = vec![("An open question".into(), 50)];
        let record = match issue {
            Issue::Economy => self.household_mood(id, "workers") - 52,
            Issue::Services => self.household_mood(id, "vulnerable") - 52,
            Issue::Order => 22 - p.unrest,
            Issue::Nation => 12 - self.nation(id).exhaustion,
            Issue::Honesty => {
                (p.legitimacy - 55) / 2 - if p.elections.dispute.is_some() { 25 } else { 0 }
            }
            Issue::Change => -(self.years_in_power(id) * 5) - 6,
        };
        t.push((
            if governs {
                "Your record"
            } else {
                "The government's record"
            }
            .into(),
            (record * sign).clamp(-30, 30),
        ));
        t.push((
            "What the party stands for".into(),
            match issue {
                Issue::Economy => x.economy.abs().min(30) / 4,
                Issue::Services => -x.economy / 4,
                Issue::Order | Issue::Nation => x.society / 4,
                Issue::Honesty => -x.society / 8,
                Issue::Change => 0,
            },
        ));
        t.push(("Party chair".into(), (x.appeal - 50) / 4));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn issue_strength(&self, id: &CountryId, party: &PartyId, issue: Issue) -> i32 {
        total(&self.issue_reasons(id, party, issue)).clamp(0, 100)
    }
    /// Tenths of a percent a message moves the national vote each week.
    pub fn message_gain(&self, id: &CountryId, party: &PartyId, issue: Issue, tone: Tone) -> i32 {
        let push = (self.issue_strength(id, party, issue) - 45) * self.salience(id, issue) / 220;
        push.clamp(-8, 8) - i32::from(tone == Tone::Attack)
    }
    pub(super) fn best_issue(&self, id: &CountryId, party: &PartyId) -> Issue {
        Issue::ALL
            .iter()
            .copied()
            .max_by_key(|i| {
                (
                    self.message_gain(id, party, *i, Tone::Positive),
                    std::cmp::Reverse(*i),
                )
            })
            .unwrap_or(Issue::Economy)
    }
    pub(super) fn open_campaign(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        if p.elections.campaign.is_some() || !p.regime.competitive() {
            return;
        }
        let Some(day) = p
            .elections
            .calendar
            .iter()
            .find(|c| c.office != ElectedOffice::Regional)
            .map(|c| c.day)
        else {
            return;
        };
        if day.units() > self.day.units() + CAMPAIGN_DAYS || day <= self.day {
            return;
        }
        let offices: Vec<ElectedOffice> = p
            .elections
            .calendar
            .iter()
            .filter(|c| c.day == day && c.office != ElectedOffice::Regional)
            .map(|c| c.office)
            .collect();
        let areas = self.vote_regions(id).len();
        let teams = p
            .parties
            .iter()
            .map(|x| Team {
                party: x.id.clone(),
                issue: self.best_issue(id, &x.id),
                tone: Tone::Positive,
                momentum: 0,
                ground: vec![0; areas],
            })
            .collect();
        let deciding = self
            .deciding_office(id)
            .is_some_and(|o| offices.contains(&o));
        let opened = self.day;
        self.polity_mut(id).elections.campaign = Some(ElectionCampaign {
            offices,
            day,
            opened,
            teams,
            debate: None,
            fraud: vec![],
            observers: false,
        });
        if deciding {
            self.rival_pledges(id);
            self.rival_lists(content, id);
        }
        self.record_politics(
            id,
            deciding,
            format!("The campaign opens. The country votes on {}.", spelled(day)),
        );
    }
    /// Every other party promises something; the winner will be held to it.
    fn rival_pledges(&mut self, id: &CountryId) {
        let day = self.day;
        let ruling = self.countries[id].ruling_party.clone();
        for x in &mut self.polity_mut(id).parties {
            if x.id == ruling {
                continue;
            }
            let strongest = x
                .factions
                .iter()
                .max_by_key(|f| (f.weight, std::cmp::Reverse(f.wing)))
                .expect("wings");
            x.pledges = vec![Pledge {
                law: strongest.wants,
                made: day,
                due: None,
            }];
        }
    }
    pub(super) fn close_campaign(&mut self, id: &CountryId) {
        self.polity_mut(id).elections.campaign = None;
    }
    pub(super) fn campaign_daily(&mut self, id: &CountryId) {
        let today = self.day;
        let live = self.polity(id).elections.campaign.is_some();
        let every = if live { 7 } else { 30 };
        if self.polity(id).regime.competitive() && today.units() % every == 3 {
            self.take_poll(id);
        }
        let Some(c) = self.polity(id).elections.campaign.clone() else {
            return;
        };
        if today <= c.opened || !(today.units() - c.opened.units()).is_multiple_of(7) {
            return;
        }
        let ruling = self.countries[id].ruling_party.clone();
        let mut order = self.national_vote(id);
        order.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut moves: Vec<(PartyId, i32)> = vec![];
        for t in &c.teams {
            let Some(x) = self.polity(id).party(&t.party) else {
                continue;
            };
            let luck = self.roll(&format!("week:{}", t.party.0), 5) - 2;
            let machine = (x.organisation - 45) / 15 + (x.cohesion - 50) / 20;
            let gain = self.message_gain(id, &t.party, t.issue, t.tone) + machine + luck;
            moves.push((
                t.party.clone(),
                if x.support < 80 { gain / 2 } else { gain },
            ));
            if t.tone == Tone::Attack
                && let Some((target, _)) = order.iter().find(|(p, _)| *p != t.party)
            {
                moves.push((target.clone(), -4));
            }
        }
        // Rival parties tour and advertise with the money they have.
        let mut tours = vec![];
        for t in c.teams.iter().filter(|t| t.party != ruling) {
            let Some(x) = self.polity(id).party(&t.party) else {
                continue;
            };
            let region = self.battleground(id, &t.party);
            if self.roll(&format!("rival:{}", t.party.0), 3) > 0 {
                tours.push((t.party.clone(), region, 9, 0));
            }
            if x.funds >= ADVERT_FUNDS + 10 && self.roll(&format!("advert:{}", t.party.0), 3) == 0 {
                tours.push((t.party.clone(), region, 14, ADVERT_FUNDS));
            }
        }
        for (party, region, gain, cost) in tours {
            self.work_region(id, &party, region, gain);
            if let Some(x) = self.polity_mut(id).party_mut(&party) {
                x.funds -= cost;
            }
        }
        for (party, gain) in moves {
            self.carry(id, &party, gain);
        }
    }
    /// Move a party's national momentum.
    pub(super) fn carry(&mut self, id: &CountryId, party: &PartyId, by: i32) {
        if let Some(c) = &mut self.polity_mut(id).elections.campaign
            && let Some(t) = c.teams.iter_mut().find(|t| &t.party == party)
        {
            t.momentum = (t.momentum + by).clamp(-MOMENTUM, MOMENTUM);
        }
    }
    pub(super) fn work_region(&mut self, id: &CountryId, party: &PartyId, region: usize, by: i32) {
        if let Some(c) = &mut self.polity_mut(id).elections.campaign
            && let Some(t) = c.teams.iter_mut().find(|t| &t.party == party)
        {
            t.ground[region] = (t.ground[region] + by).clamp(-GROUND, GROUND);
        }
    }
    /// Lead of a party over its strongest rival in a region, in tenths of a percent.
    pub fn regional_lead(&self, id: &CountryId, party: &PartyId, region: usize) -> i32 {
        let votes = self.regional_vote(id, region);
        let own = votes
            .iter()
            .find(|(p, _)| p == party)
            .map_or(0, |(_, v)| *v);
        let rival = votes
            .iter()
            .filter(|(p, _)| p != party && p != &others(id))
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        ((own - rival) / 10) as i32
    }
    /// The region where effort is most likely to change who comes first.
    pub fn battleground(&self, id: &CountryId, party: &PartyId) -> usize {
        self.vote_regions(id)
            .iter()
            .enumerate()
            .max_by_key(|(i, r)| {
                let gap = self.regional_lead(id, party, *i).abs();
                (r.weight * 100 / (gap / 10 + 6), std::cmp::Reverse(*i))
            })
            .map_or(0, |(i, _)| i)
    }
    /// One polling house asks around a thousand people. Each leans its own way.
    fn take_poll(&mut self, id: &CountryId) {
        let day = self.day;
        let house = (day.units() / 7 % HOUSES.len() as u32) as u8;
        let mut shares: Vec<(PartyId, i32)> = self
            .national_vote(id)
            .into_iter()
            .map(|(party, v)| {
                let lean = crate::stable_hash(format!("lean:{house}:{}", party.0).as_bytes());
                let lean = ((lean >> 23) % 21) as i32 - 10;
                let miss = self.roll(&format!("poll:{}", party.0), 21) - 10;
                let size = v.clamp(20, 400);
                (party, (v + (lean + miss) * size / 400).max(1))
            })
            .collect();
        let sum: i32 = shares.iter().map(|(_, v)| v).sum();
        if sum > 995 {
            for (_, v) in &mut shares {
                *v = *v * 995 / sum;
            }
        }
        let polls = &mut self.polity_mut(id).elections.polls;
        polls.push(OpinionPoll { day, house, shares });
        if polls.len() > MAX_POLLS {
            polls.remove(0);
        }
    }
    /// Average of the last three polls, in tenths of a percent.
    pub fn poll_average(&self, id: &CountryId) -> Vec<(PartyId, i32)> {
        let Some(e) = self.elections_of(id) else {
            return vec![];
        };
        let recent = &e.polls[e.polls.len().saturating_sub(3)..];
        self.polity(id)
            .parties
            .iter()
            .filter_map(|x| {
                let seen: Vec<i32> = recent
                    .iter()
                    .filter_map(|p| p.shares.iter().find(|(q, _)| *q == x.id).map(|(_, v)| *v))
                    .collect();
                (!seen.is_empty())
                    .then(|| (x.id.clone(), seen.iter().sum::<i32>() / seen.len() as i32))
            })
            .collect()
    }
    /// The strongest party outside the chair's own.
    pub(super) fn main_rival(&self, id: &CountryId) -> Option<&Party> {
        let own = &self.countries[id].ruling_party;
        self.polity(id)
            .parties
            .iter()
            .filter(|o| o.id != *own)
            .max_by_key(|o| (o.support, std::cmp::Reverse(&o.id)))
    }
    /// Chance to win the debate, before the dice.
    pub fn debate_reasons(&self, id: &CountryId, stance: DebateStance) -> Reasons {
        let Some(x) = self.own_party(id) else {
            return vec![];
        };
        let rival = self.main_rival(id).map_or(50, |r| r.appeal);
        let mut t: Reasons = vec![
            ("Even chances".into(), 50),
            ("Your party chair".into(), (x.appeal - 50) / 2),
            ("The main rival".into(), (50 - rival) / 2),
            ("Your record".into(), (self.countries[id].approval - 52) / 2),
        ];
        if stance == DebateStance::Bold {
            t.push(("Risk of an attack in the debate".into(), -6));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }

    // ---- Dishonest elections --------------------------------------------------------------

    /// Chance that one method is exposed after the vote.
    pub fn fraud_risk_reasons(&self, id: &CountryId, method: FraudMethod) -> Reasons {
        let p = self.polity(id);
        let mut t: Reasons = vec![(method.label().into(), method.risk())];
        t.push((
            "Electoral commission".into(),
            (p.elections.commission - 50) / 2,
        ));
        t.push((
            "The press".into(),
            match p.law(LawCategory::Speech) {
                Statute::StatePress => -14,
                Statute::LicensedPress => -6,
                Statute::OpenRecords => 14,
                _ => 8,
            },
        ));
        if p.elections.campaign.as_ref().is_some_and(|c| c.observers) {
            t.push(("Foreign observers".into(), 18));
        }
        t.push(("Policing and control".into(), -(p.order() / 2).clamp(0, 10)));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn fraud_risk(&self, id: &CountryId, method: FraudMethod) -> i32 {
        total(&self.fraud_risk_reasons(id, method)).clamp(4, 96)
    }
    /// Tenths of a percent a method is worth against this commission.
    pub fn fraud_worth(&self, id: &CountryId, method: FraudMethod) -> i32 {
        method.gain() * (150 - self.polity(id).elections.commission) / 100
    }
    pub(super) fn fraud_gain(&self, id: &CountryId) -> i32 {
        self.polity(id).elections.campaign.as_ref().map_or(0, |c| {
            c.fraud.iter().map(|m| self.fraud_worth(id, *m)).sum()
        })
    }
    /// The morning after: who saw what.
    pub(super) fn judge_the_count(&mut self, content: &Content, id: &CountryId) {
        let (fraud, observers) = self
            .polity(id)
            .elections
            .campaign
            .as_ref()
            .map_or((vec![], false), |c| (c.fraud.clone(), c.observers));
        if fraud.is_empty() {
            if observers {
                self.group_remember(
                    id,
                    MemoryTopic::Legitimacy,
                    5,
                    720,
                    "Observers praise the vote",
                );
                self.world_opinion(id, 1);
            }
            return;
        }
        let caught: Vec<FraudMethod> = fraud
            .iter()
            .copied()
            .filter(|m| {
                self.roll(&format!("caught:{}:{}", id.0, m.label()), 100) < self.fraud_risk(id, *m)
            })
            .collect();
        if caught.is_empty() {
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -3,
                540,
                "Rumours about the count",
            );
            return;
        }
        let weight = caught.iter().map(|m| 1 + *m as i32).sum::<i32>();
        for (topic, amount, days, reason) in [
            (
                MemoryTopic::Legitimacy,
                -(6 + 2 * weight).min(20),
                1095,
                "A stolen vote exposed",
            ),
            (
                MemoryTopic::Unrest,
                (8 + 3 * weight).min(28),
                540,
                "Crowds against the fraud",
            ),
            (
                MemoryTopic::Group(GroupKind::Civic),
                -18,
                1095,
                "They stole the vote",
            ),
        ] {
            self.group_remember(id, topic, amount, days, reason);
        }
        self.world_opinion(id, -(2 + weight).min(9));
        self.add_infamy(id, (1 + weight).min(8), "Election fraud");
        let deadline = CampaignDay::new(self.day.units() + 30);
        let own = self.own_party_mut(id);
        own.support = (own.support - 25).max(2);
        let first = lower(caught[0].label());
        self.polity_mut(id).elections.dispute = Some(Dispute {
            deadline,
            methods: caught,
            defied: false,
        });
        let place = super::super::views::name(content, id);
        self.record_politics(
            id,
            true,
            format!("Fraud is exposed: an order to {first}. The result goes to court."),
        );
        self.world_politics(
            id,
            &format!("Evidence of election fraud in {place}. Crowds demand a new vote."),
        );
    }
    /// Chance that the court lets the result stand.
    pub fn court_odds(&self, id: &CountryId) -> i32 {
        let p = self.polity(id);
        let Some(d) = &p.elections.dispute else {
            return 100;
        };
        let grave: i32 = d.methods.iter().map(|m| 5 + 4 * *m as i32).sum();
        (78 - grave - (p.elections.commission - 50) / 2
            + (p.order() / 2).min(14)
            + if d.defied { 30 } else { 0 })
        .clamp(5, 95)
    }
    pub(super) fn settle_election_dispute(&mut self, id: &CountryId) {
        let due = self
            .polity(id)
            .elections
            .dispute
            .as_ref()
            .is_some_and(|d| d.deadline <= self.day);
        if !due {
            return;
        }
        let stands = self.roll(&format!("court:{}", id.0), 100) < self.court_odds(id);
        self.polity_mut(id).elections.dispute = None;
        if stands {
            self.record_politics(
                id,
                true,
                "The court lets the result stand. Few are convinced.".into(),
            );
        } else {
            self.group_remember(id, MemoryTopic::Legitimacy, -5, 365, "Election annulled");
            self.record_politics(
                id,
                true,
                "The court annuls the election and orders a new one.".into(),
            );
            self.call_vote(id, SNAP_DAYS);
        }
    }
}
