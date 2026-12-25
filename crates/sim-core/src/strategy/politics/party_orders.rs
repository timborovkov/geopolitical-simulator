//! Orders to the governing party, the campaign and the electoral machinery.
use super::super::views::bps;
use super::contests::shift_weight;
use super::views::{lower, total};
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PartyOrder {
    /// Give a wing of the governing organisation what it asks for.
    Heed {
        wing: Wing,
    },
    /// Call a wing to order.
    Discipline {
        wing: Wing,
    },
    /// Hold a congress and turn the platform towards one wing.
    Congress {
        wing: Wing,
    },
    Recruit,
    Fundraise,
    /// Replace the chair with somebody from this wing.
    NewChair {
        wing: Wing,
    },
    AnswerChallenge {
        answer: ChairAnswer,
    },
    Message {
        issue: Issue,
        tone: Tone,
    },
    Tour {
        region: u8,
    },
    Adverts {
        region: u8,
    },
    Debate {
        stance: DebateStance,
    },
    Pledge {
        law: Statute,
    },
    Rig {
        method: FraudMethod,
    },
    Observers,
    /// Strengthen the independent electoral commission.
    Commission,
    AnswerDispute {
        answer: DisputeAnswer,
    },
    Dissolve,
    Confidence,
    /// Invite a party into the government under discussion.
    Approach {
        party: PartyId,
    },
    /// Stop the talks and govern with what there is.
    Settle,
    /// Let the next largest party try to form a government.
    StandAside,
    /// Promise a wing the vacant seats at the next congress or council.
    Elevate {
        wing: Wing,
    },
    Vet {
        vetting: Vetting,
    },
    Script {
        script: Script,
    },
    /// Found a new party and govern through it; a licensed one in closed systems.
    Found {
        /// The wing that walks out with you, or the whole government.
        with: Option<Wing>,
        course: PartyCourse,
        name: u8,
        color: u8,
    },
    /// Stand together at the next deciding vote.
    JointList {
        party: PartyId,
    },
    /// Absorb a smaller party.
    Merge {
        party: PartyId,
    },
    /// Let an underground party work in the open.
    License {
        party: PartyId,
    },
    /// Arrest the members of an underground party.
    Raid {
        party: PartyId,
    },
}
fn signed(v: i32) -> String {
    if v < 0 {
        format!("−{}", v.unsigned_abs())
    } else {
        format!("+{v}")
    }
}
/// Tenths of a percent as text: "2.4%".
pub fn tenths(v: i32) -> String {
    let sign = if v < 0 { "−" } else { "" };
    let v = v.unsigned_abs();
    format!("{sign}{}.{}%", v / 10, v % 10)
}
impl World {
    fn rested(&self, id: &CountryId, key: &str, what: &str) -> Result<(), String> {
        match self.polity(id).cooldowns.get(key) {
            Some(day) => Err(format!("{what} again from {}.", spelled(*day))),
            None => Ok(()),
        }
    }
    fn running(&self, id: &CountryId) -> Result<&ElectionCampaign, String> {
        self.polity(id).elections.campaign.as_ref().ok_or_else(|| {
            match self
                .polity(id)
                .elections
                .calendar
                .iter()
                .find(|c| c.office != ElectedOffice::Regional)
            {
                Some(c) => format!(
                    "Campaigns open {CAMPAIGN_DAYS} days before a vote. The next one is on {}.",
                    spelled(c.day)
                ),
                None => "No vote is due.".into(),
            }
        })
    }
    /// The vote or meeting that can be prepared now.
    fn preparing(&self, id: &CountryId, circle: bool) -> Result<CampaignDay, String> {
        let p = self.polity(id);
        if p.regime.competitive() {
            return Err("Voters decide this here.".into());
        }
        let next = p
            .elections
            .calendar
            .iter()
            .find(|c| (c.office == ElectedOffice::Circle) == circle)
            .ok_or("Nothing of the kind is planned.")?;
        if next.day.units() > self.day.units() + GATHERING_DAYS {
            return Err(format!(
                "Preparations begin {GATHERING_DAYS} days ahead. The date is {}.",
                spelled(next.day)
            ));
        }
        Ok(next.day)
    }
    pub(super) fn party_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &PartyOrder,
    ) -> Result<Quote, String> {
        let p = self.polity(id);
        let x = self.own_party(id).ok_or("There is no governing party.")?;
        let elected = p.regime.competitive();
        let circle = lower(circle_name(&p.regime));
        let mut q = Quote::default();
        let cash = |amount: i32| Money(bps(content, id, amount).max(1));
        let fund = |points: i32| {
            if x.funds < points {
                return Err(format!(
                    "The party has {} and this costs {}. Raise money first.",
                    self.campaign_money(content, id, x.funds),
                    self.campaign_money(content, id, points)
                ));
            }
            Ok(format!(
                "Costs {} of party money",
                self.campaign_money(content, id, points)
            ))
        };
        let region = |r: u8| {
            self.vote_regions(id)
                .get(usize::from(r))
                .ok_or("No such region.")
        };
        let only_elected = |what: &str| {
            if elected {
                Ok(())
            } else {
                Err(format!("{what} needs open elections."))
            }
        };
        match order {
            PartyOrder::Heed { wing } => {
                self.rested(id, "heed", "One concession at a time. Give way")?;
                let f = x.faction(*wing);
                q.influence = 6;
                q.lines = vec![
                    format!("+18 mood: {}", wing_name(&p.regime, *wing)),
                    "−6 mood in the other wings".into(),
                    format!(
                        "They gain weight, now {}%, and will press for {}",
                        f.weight,
                        lower(f.wants.label())
                    ),
                ];
            }
            PartyOrder::Discipline { wing } => {
                self.rested(id, "whip", "They have just been called to order. Do it")?;
                q.influence = 5;
                q.lines = vec![
                    format!("+10 unity in the {circle}"),
                    if elected {
                        "+3 legislative support".into()
                    } else {
                        "+3 elite support".into()
                    },
                    format!("−14 mood: {}", wing_name(&p.regime, *wing)),
                ];
            }
            PartyOrder::Congress { wing } => {
                only_elected("A party congress of this kind")?;
                self.rested(
                    id,
                    "congress",
                    "The last party congress was held recently. Meet",
                )?;
                if p.elections.campaign.is_some() {
                    return Err("No congress can be held in the middle of a campaign.".into());
                }
                q.influence = 12;
                q.lines = vec![
                    fund(20)?,
                    "+14 unity, +5 organisation".into(),
                    match wing {
                        Wing::Reform => "The platform moves left and in a liberal direction",
                        Wing::Centre => "The platform moves towards the voters of today",
                        Wing::OldGuard => "The platform moves right and in a traditional direction",
                    }
                    .into(),
                    format!(
                        "{} mood: {}, −6 in the other wings",
                        signed(16),
                        wing_name(&p.regime, *wing)
                    ),
                ];
            }
            PartyOrder::Recruit => {
                self.rested(
                    id,
                    "recruit",
                    "A recruitment drive is still under way. Send more",
                )?;
                if x.organisation >= 95 {
                    return Err("The party already has branches across the whole country.".into());
                }
                q.influence = 4;
                q.cash = cash(1);
                q.lines = vec![
                    format!(
                        "Organisation rises from {} to {}",
                        x.organisation,
                        (x.organisation + 9).min(100)
                    ),
                    "Better turnout, more dues and a stronger campaign".into(),
                ];
            }
            PartyOrder::Fundraise => {
                self.rested(
                    id,
                    "fundraise",
                    "The donors gave money a short time ago. You can ask them",
                )?;
                q.influence = 4;
                q.lines = vec![
                    format!(
                        "Raises about {}",
                        self.campaign_money(content, id, 18 + x.organisation / 4)
                    ),
                    format!(
                        "{}% chance that a donor becomes a scandal: −5 legitimacy for a year",
                        self.donor_risk(id)
                    ),
                ];
            }
            PartyOrder::NewChair { wing } => {
                self.rested(id, "chair", "The chair has just changed. Change it")?;
                if p.elections.challenge.is_some() {
                    return Err("Answer the challenge first.".into());
                }
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "{} makes way for a candidate of the {}",
                        x.chair,
                        lower(wing_name(&p.regime, *wing))
                    ),
                    format!("Appeal between 38 and 69. Now it is {}", x.appeal),
                    "−8 mood in the other wings, −8 unity".into(),
                ];
            }
            PartyOrder::AnswerChallenge { answer } => {
                let c = p
                    .elections
                    .challenge
                    .as_ref()
                    .ok_or("Nobody is challenging the chair.")?;
                let odds = self.chair_odds(id);
                match answer {
                    ChairAnswer::Fight => {
                        if c.fighting {
                            return Err("The fight is already on.".into());
                        }
                        q.influence = 12;
                        q.lines = vec![format!(
                            "Chance to win rises from {odds}% to {}%",
                            (odds + 14).min(92)
                        )];
                    }
                    ChairAnswer::Deal => {
                        q.influence = 6;
                        q.lines = vec![
                            format!(
                                "The challenge ends. {} gain weight and a promise on {}",
                                wing_name(&p.regime, c.wing),
                                lower(x.faction(c.wing).wants.label())
                            ),
                            "Breaking the promise costs legitimacy and votes".into(),
                        ];
                        if x.pledges.len() >= MAX_PLEDGES {
                            return Err("You have no promises left to give.".into());
                        }
                    }
                    ChairAnswer::StandDown => {
                        q.lines = vec![
                            format!("{} becomes chair at once", c.challenger),
                            "−2 unity instead of an open fight".into(),
                        ];
                    }
                }
            }
            PartyOrder::Message { issue, tone } => {
                let c = self.running(id)?;
                self.rested(
                    id,
                    "message",
                    "Voters need time to hear your message. Change it",
                )?;
                if c.team(&x.id)
                    .is_some_and(|t| t.issue == *issue && t.tone == *tone)
                {
                    return Err("That is your message already.".into());
                }
                q.influence = 2;
                q.lines = vec![
                    format!(
                        "About {} of the vote a week from this message",
                        tenths(self.message_gain(id, &x.id, *issue, *tone))
                    ),
                    format!(
                        "Voters care: {} of 100. They believe you: {} of 100",
                        self.salience(id, *issue),
                        self.issue_strength(id, &x.id, *issue)
                    ),
                ];
                if *tone == Tone::Attack {
                    q.lines.push(
                        "Costs the leading rival 0.4% a week, and makes partners harder to win"
                            .into(),
                    );
                }
            }
            PartyOrder::Tour { region: r } => {
                self.running(id)?;
                let name = region(*r)?.name;
                self.rested(id, "tour", "A campaign tour is already under way. Travel")?;
                q.influence = 3;
                q.lines = vec![
                    format!("{} of the vote in {name}", tenths(self.tour_gain(id))),
                    format!(
                        "Today you {} there by {}",
                        if self.regional_lead(id, &x.id, usize::from(*r)) >= 0 {
                            "lead"
                        } else {
                            "trail"
                        },
                        tenths(self.regional_lead(id, &x.id, usize::from(*r)).abs())
                    ),
                    "Next tour in 7 days".into(),
                ];
            }
            PartyOrder::Adverts { region: r } => {
                self.running(id)?;
                let name = region(*r)?.name;
                self.rested(id, "adverts", "Advertising is already booked. Buy more")?;
                q.lines = vec![
                    fund(ADVERT_FUNDS)?,
                    format!("+1.6% of the vote in {name}, +0.3% elsewhere"),
                    "Next booking in 7 days".into(),
                ];
            }
            PartyOrder::Debate { stance } => {
                let c = self.running(id)?;
                if c.debate.is_some() {
                    return Err("The debate has been held.".into());
                }
                if c.day.units() > self.day.units() + 35 {
                    return Err("The debate is held in the last five weeks.".into());
                }
                if *stance == DebateStance::Skip {
                    q.lines = vec!["−0.6% of the vote, and no risk of worse".into()];
                } else {
                    let odds = total(&self.debate_reasons(id, *stance)).clamp(10, 90);
                    let stake = if *stance == DebateStance::Bold {
                        28
                    } else {
                        14
                    };
                    q.influence = 3;
                    q.lines = vec![
                        format!("{odds}% chance to win the night"),
                        format!(
                            "Win: +{} of the vote. Lose: {}",
                            tenths(stake),
                            tenths(-stake)
                        ),
                    ];
                }
            }
            PartyOrder::Pledge { law } => {
                self.running(id)?;
                if p.law(law.category()) == *law {
                    return Err("That is the law already.".into());
                }
                p.law_open(*law)?;
                if x.pledges.iter().any(|g| g.law.category() == law.category()) {
                    return Err("You have already made a promise in this field.".into());
                }
                if x.pledges.len() >= MAX_PLEDGES {
                    return Err(format!(
                        "{MAX_PLEDGES} promises are as many as voters believe."
                    ));
                }
                q.lines = vec![
                    format!("{} of the vote now", tenths(self.pledge_gain(id, *law))),
                    format!(
                        "Pass it within {} years of taking office: +5 legitimacy, +1.2% support",
                        PLEDGE_DAYS / 365
                    ),
                    "Fail: −7 legitimacy for two years, −1.8% support".into(),
                ];
            }
            PartyOrder::Rig { method } => {
                let c = self.running(id)?;
                only_elected("Rigging a vote")?;
                if !self
                    .deciding_office(id)
                    .is_some_and(|o| c.offices.contains(&o))
                {
                    return Err("This vote does not decide who governs.".into());
                }
                if c.fraud.contains(method) {
                    return Err("The order has been given.".into());
                }
                q.influence = 4 + 3 * *method as i32;
                q.lines = vec![
                    format!(
                        "+{} of the vote, whatever people choose",
                        tenths(self.fraud_worth(id, *method))
                    ),
                    format!(
                        "{}% chance of exposure after the vote",
                        self.fraud_risk(id, *method)
                    ),
                    "If exposed: a court case, crowds, up to −20 legitimacy for three years".into(),
                    "Other governments lose respect, and infamy rises".into(),
                    "Even rumours cost 3 legitimacy".into(),
                ];
            }
            PartyOrder::Observers => {
                let c = self.running(id)?;
                if c.observers {
                    return Err("Observers are on their way.".into());
                }
                q.influence = 3;
                q.lines = vec![
                    "Clean vote: +5 legitimacy for two years, +1 opinion everywhere".into(),
                    "+18 to the chance that any fraud is exposed".into(),
                ];
            }
            PartyOrder::Commission => {
                self.rested(
                    id,
                    "commission",
                    "The last reform is still taking effect. Reform",
                )?;
                only_elected("An independent electoral commission")?;
                if p.elections.commission >= 95 {
                    return Err("The commission is as independent as it can be.".into());
                }
                if p.elections.campaign.is_some() {
                    return Err("The rules cannot change in the middle of a campaign.".into());
                }
                q.influence = 14;
                q.cash = cash(2);
                q.lines = vec![
                    format!(
                        "Independence rises from {} to {}",
                        p.elections.commission,
                        (p.elections.commission + 15).min(100)
                    ),
                    "+2 legitimacy for two years, and lasting trust in results".into(),
                    "Fraud is worth less and is found more often, whoever governs".into(),
                    format!("−6 mood: {}", wing_name(&p.regime, Wing::OldGuard)),
                ];
            }
            PartyOrder::AnswerDispute { answer } => {
                let d = p
                    .elections
                    .dispute
                    .as_ref()
                    .ok_or("No result is in dispute.")?;
                match answer {
                    DisputeAnswer::Rerun => {
                        q.lines = vec![
                            format!("The country votes again in {SNAP_DAYS} days"),
                            "+6 legitimacy for a year, −8 unrest".into(),
                        ];
                    }
                    DisputeAnswer::Defy => {
                        if d.defied {
                            return Err("You have made your position clear.".into());
                        }
                        q.influence = 10;
                        q.lines = vec![
                            format!(
                                "Chance that the result stands: {}% to {}%",
                                self.court_odds(id),
                                (self.court_odds(id) + 30).min(95)
                            ),
                            "−8 legitimacy for two years, +10 unrest".into(),
                            "+4 infamy".into(),
                        ];
                    }
                }
            }
            PartyOrder::Dissolve => {
                if self.deciding_office(id) != Some(ElectedOffice::Lower) {
                    return Err(
                        "Only a cabinet that answers to the lower house can dissolve it.".into(),
                    );
                }
                self.rested(id, "dissolve", "The house has only just met. Dissolve it")?;
                if p.elections.formation.is_some() {
                    return Err("Parties are still forming a government.".into());
                }
                let c = &self.countries[id];
                if c.next_election
                    .is_none_or(|d| d.units() <= self.day.units() + CAMPAIGN_DAYS)
                {
                    return Err("The country votes soon enough.".into());
                }
                q.influence = 15;
                q.lines = vec![
                    format!("The country votes in {CAMPAIGN_DAYS} days instead"),
                    format!(
                        "Polls today: {}",
                        tenths(
                            self.poll_average(id)
                                .iter()
                                .find(|(k, _)| *k == x.id)
                                .map_or(x.support, |(_, v)| *v)
                        )
                    ),
                    "−1.0% support from voters who see through it".into(),
                ];
            }
            PartyOrder::Confidence => {
                if p.regime != Regime::Parliamentary {
                    return Err(
                        "Only parliamentary cabinets live by the confidence of the house.".into(),
                    );
                }
                self.rested(id, "confidence", "The house has voted recently. Ask")?;
                if p.elections.campaign.is_some() || p.elections.formation.is_some() {
                    return Err("Not while the country is choosing a government.".into());
                }
                q.influence = 5;
                q.lines = vec![
                    format!("{}% chance to win", self.confidence_odds(id)),
                    "Win: +8 legislative support, +8 unity".into(),
                    format!("Lose: an election in {SNAP_DAYS} days, −6 legitimacy"),
                ];
            }
            PartyOrder::Approach { party } => {
                let f = p
                    .elections
                    .formation
                    .as_ref()
                    .ok_or("No government is being formed.")?;
                if f.lead != x.id {
                    return Err(format!(
                        "{} is leading the talks.",
                        self.party_name(content, id, &f.lead)
                    ));
                }
                if f.settled {
                    return Err("The agreement is ready to sign.".into());
                }
                if *party == x.id || f.partners.contains(party) || p.party(party).is_none() {
                    return Err("Already at the table.".into());
                }
                if f.refused.contains(party) {
                    return Err("They have said no.".into());
                }
                q.influence = 4;
                q.lines = vec![
                    format!(
                        "{}% chance that they join",
                        self.partner_odds(id, &x.id, party)
                    ),
                    format!(
                        "Brings {}% of the house",
                        self.house_share(id, std::slice::from_ref(party))
                    ),
                    "A refusal is final".into(),
                ];
            }
            PartyOrder::Settle | PartyOrder::StandAside => {
                let f = p
                    .elections
                    .formation
                    .as_ref()
                    .ok_or("No government is being formed.")?;
                if f.lead != x.id {
                    return Err(format!(
                        "{} is leading the talks.",
                        self.party_name(content, id, &f.lead)
                    ));
                }
                if *order == PartyOrder::Settle {
                    if f.settled {
                        return Err("The agreement is ready to sign.".into());
                    }
                    let mut all = f.partners.clone();
                    all.push(x.id.clone());
                    q.lines = vec![
                        format!(
                            "A minority government with {}% of the house",
                            self.house_share(id, &all)
                        ),
                        "Expect votes of confidence".into(),
                    ];
                } else {
                    q.lines = vec![
                        "Another party forms the government and you govern through it".into(),
                        "Your party keeps its unity and its good name".into(),
                    ];
                }
            }
            PartyOrder::Elevate { wing } => {
                let day = self.preparing(id, true)?;
                if p.elections.gathering.as_ref().and_then(|g| g.elevated) == Some(*wing) {
                    return Err("They have your word already.".into());
                }
                q.influence = 8;
                q.lines = vec![
                    format!(
                        "{} gain seats on {}",
                        wing_name(&p.regime, *wing),
                        spelled(day)
                    ),
                    "+8 to the chance of confirming the leadership, once".into(),
                    "+14 mood in that wing, −5 in the others".into(),
                ];
            }
            PartyOrder::Vet { vetting } => {
                self.preparing(id, false)?;
                if !self.vetted_vote(id) {
                    return Err("Only one list stands here.".into());
                }
                if p.elections.gathering.as_ref().and_then(|g| g.vetting) == Some(*vetting) {
                    return Err("Those are the instructions already.".into());
                }
                let (left, turnout, mood) = Self::vetting_effects(*vetting);
                q.influence = 4;
                q.lines = vec![
                    if left > 100 {
                        format!("Rivals do {}% better than usual", left - 100)
                    } else {
                        format!("Rivals keep {left}% of their usual vote")
                    },
                    format!("Turnout about {turnout}%"),
                    format!("{} legitimacy for two years", signed(mood)),
                ];
                if *vetting == Vetting::Strict {
                    q.lines
                        .push("+9 unrest and −12 approval among civic movements".into());
                }
            }
            PartyOrder::Script { script } => {
                self.preparing(id, false)?;
                if self.appointed_house(id) {
                    return Err("Nobody votes here: the ruler appoints the assembly.".into());
                }
                if self.vetted_vote(id) {
                    return Err("Rival candidates stand here. Decide who may run instead.".into());
                }
                if p.elections.gathering.as_ref().and_then(|g| g.script) == Some(*script) {
                    return Err("Those are the instructions already.".into());
                }
                let (turnout, share) = script.figures();
                let (authority, loyalty, unrest) = self.script_effects(id, *script);
                q.influence = 2;
                q.lines = vec![
                    format!("Announced: {share}% in favour on a turnout of {turnout}%"),
                    format!("{} legitimacy", signed(authority)),
                    format!(
                        "{} loyalty of the inner circle, which sees the figure",
                        signed(loyalty)
                    ),
                ];
                if unrest > 0 {
                    q.lines.push(format!("+{unrest} unrest: few believe it"));
                }
            }
            PartyOrder::Found {
                with,
                course,
                name,
                color,
            } => return self.found_terms(content, id, *with, *course, *name, *color),
            PartyOrder::JointList { party } => return self.list_terms(id, party),
            PartyOrder::Merge { party } => return self.merge_terms(content, id, party),
            PartyOrder::License { party } => return self.licence_terms(id, party),
            PartyOrder::Raid { party } => return self.raid_terms(id, party),
        }
        Ok(q)
    }
    pub fn donor_risk(&self, id: &CountryId) -> i32 {
        match self.law_in_force(id, LawCategory::Speech) {
            Statute::StatePress => 3,
            Statute::LicensedPress => 7,
            Statute::OpenRecords => 18,
            _ => 13,
        }
    }
    /// Tenths of a percent one tour wins in a region.
    pub fn tour_gain(&self, id: &CountryId) -> i32 {
        self.own_party(id).map_or(10, |x| {
            (10 + (x.appeal - 50) / 5 + (x.organisation - 50) / 10).clamp(4, 20)
        })
    }
    /// Tenths of a percent a promise wins today.
    pub fn pledge_gain(&self, id: &CountryId, law: Statute) -> i32 {
        let reach: i32 = self
            .law_leanings(id, law)
            .iter()
            .map(|l| l.clout * l.lean)
            .sum();
        (6 + reach / 12).clamp(-10, 22)
    }
    pub(super) fn party_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &PartyOrder,
    ) -> Result<(), String> {
        let party = self.countries[id].ruling_party.clone();
        let regime = self.polity(id).regime.clone();
        let elected = regime.competitive();
        let rest = |world: &mut Self, key: &str, days: u32| {
            world.set_politics_cooldown(id, key.into(), days);
        };
        let please = |x: &mut Party, wing: Wing, up: i32, down: i32| {
            for f in &mut x.factions {
                f.mood = (f.mood + if f.wing == wing { up } else { down }).clamp(0, 100);
            }
        };
        let text = match order {
            PartyOrder::Heed { wing } => {
                rest(self, "heed", 150);
                let x = self.own_party_mut(id);
                please(x, *wing, 18, -6);
                shift_weight(&mut x.factions, *wing, 4);
                format!(
                    "The {} get their way this time.",
                    lower(wing_name(&regime, *wing))
                )
            }
            PartyOrder::Discipline { wing } => {
                rest(self, "whip", 150);
                let x = self.own_party_mut(id);
                please(x, *wing, -14, 0);
                x.cohesion = (x.cohesion + 10).min(100);
                let c = &mut **self.countries.get_mut(id).expect("country");
                let backing = if elected {
                    &mut c.legislative_support
                } else {
                    &mut c.elite_support
                };
                *backing = (*backing + 3).min(100);
                format!(
                    "The {} are called to order.",
                    lower(wing_name(&regime, *wing))
                )
            }
            PartyOrder::Congress { wing } => {
                rest(self, "congress", CONGRESS_REST_DAYS);
                let e = &self.polity(id).elections;
                let mood = (e.mood_economy, e.mood_society);
                let x = self.own_party_mut(id);
                x.funds -= 20;
                x.cohesion = (x.cohesion + 14).min(100);
                x.organisation = (x.organisation + 5).min(100);
                please(x, *wing, 16, -6);
                let (a, b) = match wing {
                    Wing::Reform => (-8, -10),
                    Wing::Centre => (
                        (mood.0 - x.economy).clamp(-8, 8),
                        (mood.1 - x.society).clamp(-8, 8),
                    ),
                    Wing::OldGuard => (8, 10),
                };
                x.economy = (x.economy + a).clamp(-100, 100);
                x.society = (x.society + b).clamp(-100, 100);
                "Delegates cheer, argue and adopt a new platform.".into()
            }
            PartyOrder::Recruit => {
                rest(self, "recruit", 180);
                let x = self.own_party_mut(id);
                x.organisation = (x.organisation + 9).min(100);
                "New branches open across the country.".into()
            }
            PartyOrder::Fundraise => {
                rest(self, "fundraise", 120);
                let risk = self.donor_risk(id);
                let x = self.own_party_mut(id);
                x.funds = (x.funds + 18 + x.organisation / 4).min(MAX_FUNDS);
                if self.roll(&format!("donor:{}", id.0), 100) < risk {
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        -5,
                        365,
                        "Party funding scandal",
                    );
                    "The party receives the money, but a journalist obtains the list of donors."
                        .into()
                } else {
                    "Donors open their wallets.".into()
                }
            }
            PartyOrder::NewChair { wing } => {
                rest(self, "chair", 540);
                let name = self.new_chair(id, &party, Some(*wing));
                let x = self.own_party_mut(id);
                x.cohesion = (x.cohesion - 8).max(0);
                format!(
                    "{name} takes the chair of the governing {}.",
                    lower(circle_name(&regime))
                )
            }
            PartyOrder::AnswerChallenge { answer } => {
                let c = self
                    .polity(id)
                    .elections
                    .challenge
                    .clone()
                    .ok_or("No challenge")?;
                match answer {
                    ChairAnswer::Fight => {
                        if let Some(c) = &mut self.polity_mut(id).elections.challenge {
                            c.fighting = true;
                        }
                        "The chair campaigns for the votes of every wing.".into()
                    }
                    ChairAnswer::Deal => {
                        rest(self, "challenge", 540);
                        let day = self.day;
                        self.polity_mut(id).elections.challenge = None;
                        let x = self.own_party_mut(id);
                        let law = x.faction(c.wing).wants;
                        if !x.pledges.iter().any(|g| g.law.category() == law.category()) {
                            x.pledges.push(Pledge {
                                law,
                                made: day,
                                due: Some(CampaignDay::new(day.units() + PLEDGE_DAYS)),
                            });
                        }
                        please(x, c.wing, 16, -4);
                        shift_weight(&mut x.factions, c.wing, 6);
                        format!("{} withdraws in return for a promise.", c.challenger)
                    }
                    ChairAnswer::StandDown => {
                        rest(self, "challenge", 540);
                        self.polity_mut(id).elections.challenge = None;
                        self.new_chair(id, &party, Some(c.wing));
                        let x = self.own_party_mut(id);
                        x.chair.clone_from(&c.challenger);
                        x.cohesion = (x.cohesion - 2).max(0);
                        format!("{} takes over without a fight.", c.challenger)
                    }
                }
            }
            PartyOrder::Message { issue, tone } => {
                rest(self, "message", 14);
                if let Some(c) = &mut self.polity_mut(id).elections.campaign
                    && let Some(t) = c.teams.iter_mut().find(|t| t.party == party)
                {
                    t.issue = *issue;
                    t.tone = *tone;
                }
                format!(
                    "The government's campaign now concentrates on one issue: {}.",
                    lower(issue.label())
                )
            }
            PartyOrder::Tour { region } => {
                rest(self, "tour", 7);
                let gain = self.tour_gain(id);
                self.work_region(id, &party, usize::from(*region), gain);
                format!(
                    "The campaign bus tours {}.",
                    self.vote_regions(id)[usize::from(*region)].name
                )
            }
            PartyOrder::Adverts { region } => {
                rest(self, "adverts", 7);
                self.own_party_mut(id).funds -= ADVERT_FUNDS;
                self.work_region(id, &party, usize::from(*region), 13);
                self.carry(id, &party, 3);
                format!(
                    "Your posters cover {}.",
                    self.vote_regions(id)[usize::from(*region)].name
                )
            }
            PartyOrder::Debate { stance } => {
                let rival = self
                    .main_rival(id)
                    .map_or_else(|| party.clone(), |r| r.id.clone());
                let odds = total(&self.debate_reasons(id, *stance)).clamp(10, 90);
                let won = *stance != DebateStance::Skip
                    && self.roll(&format!("debate:{}", id.0), 100) < odds;
                let stake = match stance {
                    DebateStance::Skip => 6,
                    DebateStance::Steady => 14,
                    DebateStance::Bold => 28,
                };
                self.carry(id, &party, if won { stake } else { -stake });
                let day = self.day;
                if let Some(c) = &mut self.polity_mut(id).elections.campaign {
                    c.debate = Some((day, if won { party.clone() } else { rival }));
                }
                match (stance, won) {
                    (DebateStance::Skip, _) => "You do not attend the television debate, and your rivals criticise your absence.",
                    (_, true) => "Viewers judge that you won the television debate.",
                    _ => "The debate goes badly and is reported all week.",
                }
                .into()
            }
            PartyOrder::Pledge { law } => {
                let gain = self.pledge_gain(id, *law);
                let day = self.day;
                self.carry(id, &party, gain);
                self.own_party_mut(id).pledges.push(Pledge {
                    law: *law,
                    made: day,
                    due: None,
                });
                format!("You promise the country: {}.", lower(law.label()))
            }
            PartyOrder::Rig { method } => {
                if let Some(c) = &mut self.polity_mut(id).elections.campaign {
                    c.fraud.push(*method);
                    c.fraud.sort_unstable();
                }
                // Only the government itself hears of this.
                self.event(id, false, "Secret instructions are given about the vote.");
                return Ok(());
            }
            PartyOrder::Observers => {
                if let Some(c) = &mut self.polity_mut(id).elections.campaign {
                    c.observers = true;
                }
                "Foreign observers are invited to watch the vote.".into()
            }
            PartyOrder::Commission => {
                rest(self, "commission", 540);
                let e = &mut self.polity_mut(id).elections;
                e.commission = (e.commission + 15).min(100);
                let x = self.own_party_mut(id);
                please(x, Wing::Reform, 6, 0);
                please(x, Wing::OldGuard, -6, 0);
                self.group_remember(id, MemoryTopic::Legitimacy, 2, 730, "Clean election reform");
                "The electoral commission gains independent judges, a larger budget and stronger powers.".into()
            }
            PartyOrder::AnswerDispute { answer } => match answer {
                DisputeAnswer::Rerun => {
                    self.polity_mut(id).elections.dispute = None;
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        6,
                        365,
                        "A second, honest vote",
                    );
                    self.group_remember(id, MemoryTopic::Unrest, -8, 365, "A second, honest vote");
                    self.call_vote(id, SNAP_DAYS);
                    "The government agrees to hold the vote again.".into()
                }
                DisputeAnswer::Defy => {
                    if let Some(d) = &mut self.polity_mut(id).elections.dispute {
                        d.defied = true;
                    }
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        -8,
                        730,
                        "The court was defied",
                    );
                    self.group_remember(id, MemoryTopic::Unrest, 10, 365, "The court was defied");
                    self.add_infamy(id, 4, "Defied the court over a stolen vote");
                    "Ministers refuse to accept the ruling of the court.".into()
                }
            },
            PartyOrder::Dissolve => {
                rest(self, "dissolve", 730);
                self.call_vote(id, CAMPAIGN_DAYS);
                let x = self.own_party_mut(id);
                x.support = (x.support - 10).max(2);
                format!("The house is dissolved. The country votes in {CAMPAIGN_DAYS} days.")
            }
            PartyOrder::Confidence => {
                self.confidence_vote(id);
                return Ok(());
            }
            PartyOrder::Approach { party: other } => {
                let name = self.party_name(content, id, other);
                if self.approach(id, other) {
                    format!("{name} agrees to govern with you.")
                } else {
                    format!("{name} walks away from the talks.")
                }
            }
            PartyOrder::Settle => {
                if let Some(f) = &mut self.polity_mut(id).elections.formation {
                    f.settled = true;
                }
                "You will govern without a majority.".into()
            }
            PartyOrder::StandAside => {
                let next = self
                    .polity(id)
                    .chambers
                    .iter()
                    .find(|c| c.kind == ChamberKind::Lower)
                    .and_then(|c| {
                        c.benches
                            .iter()
                            .find(|b| b.party != party && b.party != others(id))
                    })
                    .map(|b| b.party.clone())
                    .ok_or("Nobody else can form a government.")?;
                let day = self.day;
                self.polity_mut(id).elections.formation = Some(CoalitionTalks {
                    since: day,
                    deadline: CampaignDay::new(day.units() + 21),
                    lead: next.clone(),
                    partners: vec![],
                    refused: vec![],
                    settled: false,
                });
                let x = self.own_party_mut(id);
                x.cohesion = (x.cohesion + 6).min(100);
                format!(
                    "{} is asked to form a government.",
                    self.party_name(content, id, &next)
                )
            }
            PartyOrder::Elevate { wing } => {
                self.prepare(id).elevated = Some(*wing);
                format!(
                    "The {} are promised new seats.",
                    lower(wing_name(&regime, *wing))
                )
            }
            PartyOrder::Vet { vetting } => {
                self.prepare(id).vetting = Some(*vetting);
                format!(
                    "The guardians receive instructions on which candidates to approve: {}.",
                    lower(vetting.label())
                )
            }
            PartyOrder::Script { script } => {
                self.prepare(id).script = Some(*script);
                self.event(
                    id,
                    false,
                    "The interior ministry is told the result before the vote.",
                );
                return Ok(());
            }
            PartyOrder::Found {
                with,
                course,
                name,
                color,
            } => {
                let day = CampaignDay::new(self.day.units() + FOUNDING_DAYS);
                self.call_founding(
                    id,
                    FoundingPlan {
                        day,
                        with: *with,
                        course: *course,
                        name: *name,
                        color: *color,
                    },
                )
            }
            PartyOrder::JointList { party } => self.propose_list(content, id, party),
            PartyOrder::Merge { party } => self.propose_merger(content, id, party),
            PartyOrder::License { party } => self.license(id, party),
            PartyOrder::Raid { party } => self.raid(id, party),
        };
        self.record_politics(id, false, text);
        Ok(())
    }
    fn prepare(&mut self, id: &CountryId) -> &mut Gathering {
        self.polity_mut(id)
            .elections
            .gathering
            .get_or_insert_default()
    }
}
