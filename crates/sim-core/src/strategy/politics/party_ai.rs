//! How governments the player does not control run their party and their elections.
use super::views::total;
use super::*;

impl World {
    fn party_order(&mut self, content: &Content, id: &CountryId, order: PartyOrder) -> bool {
        self.ai_order(
            content,
            id,
            StrategyAction::Politics(PoliticsOrder::Party(order)),
        )
    }
    /// Weekly: a campaign does not wait for the monthly round.
    pub(super) fn party_ai_weekly(&mut self, content: &Content, id: &CountryId) {
        let e = &self.polity(id).elections;
        if let Some(d) = &e.dispute {
            let harsh = self.temptation(id) >= 25;
            if !harsh && self.court_odds(id) < 55 {
                let answer = DisputeAnswer::Rerun;
                self.party_order(content, id, PartyOrder::AnswerDispute { answer });
            } else if harsh && !d.defied {
                let answer = DisputeAnswer::Defy;
                self.party_order(content, id, PartyOrder::AnswerDispute { answer });
            }
        }
        let Some(c) = self.polity(id).elections.campaign.clone() else {
            return;
        };
        let party = self.countries[id].ruling_party.clone();
        let Some(team) = c.team(&party) else { return };
        let issue = self.best_issue(id, &party);
        let trailing = self.national_lead(id) < 0;
        let tone = if trailing {
            Tone::Attack
        } else {
            Tone::Positive
        };
        if issue != team.issue || tone != team.tone {
            self.party_order(content, id, PartyOrder::Message { issue, tone });
        }
        let region = self.battleground(id, &party) as u8;
        self.party_order(content, id, PartyOrder::Tour { region });
        if self
            .own_party(id)
            .is_some_and(|x| x.funds >= ADVERT_FUNDS + 15)
        {
            self.party_order(content, id, PartyOrder::Adverts { region });
        }
        if c.debate.is_none() && c.day.units() <= self.day.units() + 21 {
            let odds = total(&self.debate_reasons(id, DebateStance::Steady));
            let stance = if trailing {
                DebateStance::Bold
            } else if odds < 36 {
                DebateStance::Skip
            } else {
                DebateStance::Steady
            };
            self.party_order(content, id, PartyOrder::Debate { stance });
        }
        let deciding = self
            .deciding_office(id)
            .is_some_and(|o| c.offices.contains(&o));
        if !deciding {
            return;
        }
        let own = self.own_party(id).expect("governing party");
        if own.pledges.is_empty() {
            let law = own.factions.iter().map(|f| f.wants).max_by_key(|l| {
                (
                    self.pledge_gain(id, *l) + self.law_odds(id, *l).advance / 5,
                    *l,
                )
            });
            if let Some(law) = law {
                self.party_order(content, id, PartyOrder::Pledge { law });
            }
        }
        let pull = self.temptation(id);
        if pull <= 0 {
            if !c.observers && self.ai_chance(id, "observers", 15) {
                self.party_order(content, id, PartyOrder::Observers);
            }
            return;
        }
        // The further behind, the bolder the interior ministry becomes.
        let need = 60 - self.national_lead(id);
        let mut have = self.fraud_gain(id);
        for method in FraudMethod::ALL {
            if have < need
                && pull >= 7 * (*method as i32) + 4
                && self.ai_chance(id, method.label(), pull.min(40))
                && self.party_order(content, id, PartyOrder::Rig { method: *method })
            {
                have += self.fraud_worth(id, *method);
            }
        }
    }
    /// How ready a government is to cheat, from its own laws and standing.
    pub(super) fn temptation(&self, id: &CountryId) -> i32 {
        let p = self.polity(id);
        let press = match p.law(LawCategory::Speech) {
            Statute::StatePress => 30,
            Statute::LicensedPress => 14,
            Statute::OpenRecords => -30,
            _ => -14,
        };
        2 * p.order() + press + (55 - p.legitimacy) / 3 - p.elections.commission / 3
    }
    /// Lead of the governing party over its main rival in the national vote.
    pub fn national_lead(&self, id: &CountryId) -> i32 {
        let own = &self.countries[id].ruling_party;
        let votes = self.national_vote(id);
        let mine = votes.iter().find(|(p, _)| p == own).map_or(0, |(_, v)| *v);
        let best = votes
            .iter()
            .filter(|(p, _)| p != own)
            .map(|(_, v)| *v)
            .max()
            .unwrap_or(0);
        mine - best
    }
    /// Monthly: hold the party together and prepare what is coming.
    pub(super) fn party_ai(&mut self, content: &Content, id: &CountryId) {
        let elected = self.polity(id).regime.competitive();
        if let Some(c) = self.polity(id).elections.challenge.clone()
            && !c.fighting
        {
            let answer = if self.chair_odds(id) >= 45 {
                ChairAnswer::Fight
            } else {
                ChairAnswer::Deal
            };
            if !self.party_order(content, id, PartyOrder::AnswerChallenge { answer }) {
                self.party_order(
                    content,
                    id,
                    PartyOrder::AnswerChallenge {
                        answer: ChairAnswer::Fight,
                    },
                );
            }
        }
        if !elected {
            self.closed_ai(content, id);
            return;
        }
        let rich = self.nation(id).influence >= 6_000;
        let x = self.own_party(id).expect("governing party").clone();
        let sour = x
            .factions
            .iter()
            .min_by_key(|f| (f.mood, f.wing))
            .expect("wings")
            .clone();
        if rich && x.cohesion < 44 {
            if sour.mood < 42 && self.ai_chance(id, "heed", 50) {
                self.party_order(content, id, PartyOrder::Heed { wing: sour.wing });
            } else if self.ai_chance(id, "congress", 25) {
                self.party_order(content, id, PartyOrder::Congress { wing: Wing::Centre });
            }
        }
        if rich && x.appeal < 36 && self.ai_chance(id, "chair", 15) {
            self.party_order(content, id, PartyOrder::NewChair { wing: sour.wing });
        }
        if x.funds < 60 && self.ai_chance(id, "funds", 20) {
            self.party_order(content, id, PartyOrder::Fundraise);
        }
        if rich && x.organisation < 48 && self.ai_chance(id, "recruit", 15) {
            self.party_order(content, id, PartyOrder::Recruit);
        }
        if rich
            && self.temptation(id) < 5
            && self.polity(id).elections.commission < 80
            && self.ai_chance(id, "commission", 2)
        {
            self.party_order(content, id, PartyOrder::Commission);
        }
        self.ai_partners(content, id);
        // A good moment to go to the country early.
        let far = self.countries[id]
            .next_election
            .is_some_and(|d| d.units() > self.day.units() + 365);
        let sitting = self.years_in_power(id) >= 2;
        if far && sitting && self.national_lead(id) > 110 && self.ai_chance(id, "dissolve", 4) {
            self.party_order(content, id, PartyOrder::Dissolve);
        }
        // A cabinet running out of friends asks the house to choose.
        let weak = self.countries[id].legislative_support < 50;
        if weak && self.confidence_odds(id) >= 70 && self.ai_chance(id, "confidence", 20) {
            self.party_order(content, id, PartyOrder::Confidence);
        }
    }
    /// Look for partners before a vote, absorb a small ally, or, very rarely, start again.
    fn ai_partners(&mut self, content: &Content, id: &CountryId) {
        let own = self.own_party(id).expect("governing party").clone();
        let near = |floor: i32, largest: i32| {
            self.polity(id)
                .parties
                .iter()
                .filter(|x| x.id != own.id && x.support <= largest && own.closeness(x) >= floor)
                .max_by_key(|x| (own.closeness(x), std::cmp::Reverse(&x.id)))
                .map(|x| x.id.clone())
        };
        let (ally, small) = (near(70, 1000), near(82, 110));
        if self.national_lead(id) < 60
            && let Some(party) = ally
            && self.ai_chance(id, "list", 15)
        {
            self.party_order(content, id, PartyOrder::JointList { party });
        }
        let influence = self.nation(id).influence;
        if influence >= 7_000
            && let Some(party) = small
            && self.ai_chance(id, "merge", 2)
        {
            self.party_order(content, id, PartyOrder::Merge { party });
        }
        // A leader with a name and a party in ruins.
        let popular = self.countries[id].approval >= 58;
        if influence >= 9_000
            && popular
            && own.cohesion < 36
            && self.years_in_power(id) >= 2
            && self.ai_chance(id, "found", 4)
        {
            let e = &self.polity(id).elections;
            let course = PartyCourse::nearest(e.mood_economy, e.mood_society);
            let name = self.founding_names(id, course).first().map(|(i, _)| *i);
            let color = (0..PARTY_COLORS.len() as u8)
                .find(|c| self.polity(id).parties.iter().all(|x| x.color != Some(*c)));
            if let (Some(name), Some(color)) = (name, color) {
                let order = PartyOrder::Found {
                    with: None,
                    course,
                    name,
                    color,
                };
                self.party_order(content, id, order);
            }
        }
    }
    /// Raid or license whoever meets in secret.
    fn ai_underground(&mut self, content: &Content, id: &CountryId) {
        let p = self.polity(id);
        let Some(x) = p
            .parties
            .iter()
            .find(|x| x.standing == PartyStanding::Underground && x.support >= 45)
        else {
            return;
        };
        let party = x.id.clone();
        let mild = p.legitimacy < 45 && p.loyalty >= 55 && p.regime != Regime::AbsoluteMonarchy;
        if mild && self.ai_chance(id, "license", 10) {
            self.party_order(content, id, PartyOrder::License { party });
        } else if self.nation(id).influence >= 4_000 && self.ai_chance(id, "raid", 12) {
            self.party_order(content, id, PartyOrder::Raid { party });
        }
    }
    /// Bring promises, and now and then a wing's wish, before the house.
    pub(super) fn party_programme(&mut self, content: &Content, id: &CountryId) {
        if self.polity(id).bill.is_some() {
            return;
        }
        let Some(x) = self.own_party(id) else { return };
        let mut wanted: Vec<Statute> = x
            .pledges
            .iter()
            .filter(|g| g.due.is_some())
            .map(|g| g.law)
            .collect();
        if x.cohesion < 50
            && let Some(f) = x.factions.iter().max_by_key(|f| (f.weight, f.wing))
        {
            wanted.push(f.wants);
        }
        for law in wanted {
            if self.law_outlook(id, law).chance >= 30
                && self.ai_chance(id, "programme", 40)
                && self.ai_order(
                    content,
                    id,
                    StrategyAction::Politics(PoliticsOrder::Propose { law, decree: false }),
                )
            {
                return;
            }
        }
    }
    fn closed_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_underground(content, id);
        let e = &self.polity(id).elections;
        let ready = |world: &Self, circle: bool| {
            world.polity(id).elections.calendar.iter().any(|c| {
                (c.office == ElectedOffice::Circle) == circle
                    && c.day.units() <= world.day.units() + GATHERING_DAYS
            })
        };
        let set = e.gathering.clone().unwrap_or_default();
        if ready(self, true) && set.elevated.is_none() {
            // Buy off whoever could do most harm.
            let wing = self.own_party(id).and_then(|x| {
                x.factions
                    .iter()
                    .max_by_key(|f| (f.weight * (90 - f.mood), f.wing))
                    .map(|f| f.wing)
            });
            if let Some(wing) = wing {
                self.party_order(content, id, PartyOrder::Elevate { wing });
            }
        }
        if !ready(self, false) {
            return;
        }
        if self.vetted_vote(id) {
            if set.vetting.is_none() {
                let p = self.polity(id);
                let vetting = if p.loyalty < 42 || p.legitimacy >= 62 && p.unrest < 25 {
                    Vetting::Strict
                } else if p.unrest >= 38 || p.legitimacy < 42 {
                    Vetting::Lenient
                } else {
                    Vetting::Selective
                };
                self.party_order(content, id, PartyOrder::Vet { vetting });
            }
        } else if set.script.is_none() && !self.appointed_house(id) {
            let p = self.polity(id);
            let script = if p.loyalty < 40 || p.regime == Regime::Personalist {
                Script::Unanimous
            } else if p.legitimacy < 45 {
                Script::Modest
            } else {
                Script::Solid
            };
            self.party_order(content, id, PartyOrder::Script { script });
        }
        let x = self.own_party(id).expect("ruling circle");
        if x.cohesion < 42 && self.nation(id).influence >= 6_000 {
            let wing = x
                .factions
                .iter()
                .min_by_key(|f| (f.mood, f.wing))
                .map_or(Wing::Centre, |f| f.wing);
            self.party_order(content, id, PartyOrder::Heed { wing });
        }
    }
}
