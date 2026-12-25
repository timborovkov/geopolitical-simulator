//! Elections: systems, calendars, the count, and who governs afterwards.
//!
//! The campaign's older election engine still owns the date of the vote that decides
//! the government and every change of cabinet. In grand-strategy campaigns it asks this
//! module for the result instead of reading it off public approval alone.
use super::party_data::{VoteRegion, regions, terms};
use super::views::total;
use super::*;

political_enum!(
    /// What people are voting for.
    ElectedOffice {
        Presidency => "Presidency", Lower => "Lower house", Upper => "Upper house",
        Circle => "Ruling circle", Regional => "Regions",
    }
);
political_enum!(
    /// How votes become seats.
    BallotSystem {
        FirstPastThePost => "First past the post", Proportional => "Proportional",
        Mixed => "Mixed", TwoRound => "Two rounds",
    }
);
/// Days a campaign lasts before the vote.
pub const CAMPAIGN_DAYS: u32 = 60;
/// Days parties have to agree on a government after a hung result.
pub const FORMATION_DAYS: u32 = 42;
/// A snap or rerun election is held this many days after it is called.
pub const SNAP_DAYS: u32 = 45;
const HISTORY: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElectionState {
    /// Upcoming votes, soonest first.
    pub calendar: Vec<Contest>,
    /// Party of the head of state in presidential and semi-presidential systems.
    pub president: Option<PartyId>,
    pub in_power_since: CampaignDay,
    /// Where voters lean today, -60 to 60.
    pub mood_economy: i32,
    pub mood_society: i32,
    /// Strength of the independent electoral commission, 0 to 100.
    pub commission: i32,
    pub polls: Vec<OpinionPoll>,
    pub campaign: Option<ElectionCampaign>,
    pub results: Vec<ElectionResult>,
    pub formation: Option<CoalitionTalks>,
    pub challenge: Option<ChairContest>,
    pub dispute: Option<Dispute>,
    pub gathering: Option<Gathering>,
    /// Parties that stand together at the next deciding vote.
    pub lists: Vec<JointList>,
    pub founding: Option<FoundingPlan>,
    /// Party that runs each vote region, in map order; empty in closed systems.
    pub regions_held: Vec<PartyId>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Contest {
    pub office: ElectedOffice,
    pub day: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OpinionPoll {
    pub day: CampaignDay,
    /// Which of the three polling houses asked.
    pub house: u8,
    /// Tenths of a percent for each listed party.
    pub shares: Vec<(PartyId, i32)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ElectionResult {
    pub day: CampaignDay,
    pub office: ElectedOffice,
    /// Percent of the electorate who voted, as officially reported.
    pub turnout: i32,
    /// Tenths of a percent, largest first, as officially reported.
    pub votes: Vec<(PartyId, i32)>,
    pub before: Vec<Bench>,
    pub after: Vec<Bench>,
    /// Leading party of each region, in map order, with tenths of a percent.
    pub regions: Vec<(PartyId, i32)>,
    pub exit_poll: Vec<(PartyId, i32)>,
    pub winner: PartyId,
    /// Second round or electoral college: winner, runner-up, and the split between them.
    pub decider: Option<(PartyId, i32, PartyId, i32)>,
    /// False when the vote was arranged, vetted or believed to be stolen.
    pub trusted: bool,
}
/// Parties bargaining over a government after nobody won.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CoalitionTalks {
    pub since: CampaignDay,
    pub deadline: CampaignDay,
    pub lead: PartyId,
    pub partners: Vec<PartyId>,
    pub refused: Vec<PartyId>,
    /// Ready to be sworn in today.
    pub settled: bool,
}
/// A result under challenge in court.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Dispute {
    pub deadline: CampaignDay,
    pub methods: Vec<FraudMethod>,
    pub defied: bool,
}
impl ElectionState {
    pub(super) fn opening(d: &CountryDefinition, commission: i32, day: CampaignDay) -> Self {
        Self {
            calendar: calendar(&d.id, &d.regime, day, true),
            president: opening_president(&d.id, &d.regime, &d.ruling_party),
            in_power_since: day,
            mood_economy: 0,
            mood_society: 0,
            commission,
            polls: vec![],
            campaign: None,
            results: vec![],
            formation: None,
            challenge: None,
            dispute: None,
            gathering: None,
            lists: vec![],
            founding: None,
            regions_held: vec![],
        }
    }
    pub fn next(&self, office: ElectedOffice) -> Option<CampaignDay> {
        self.calendar
            .iter()
            .find(|c| c.office == office)
            .map(|c| c.day)
    }
    /// Give a party's offices to its heir.
    pub(super) fn hand_over(&mut self, party: &PartyId, heir: Option<&PartyId>) {
        let Some(heir) = heir else { return };
        for x in self.regions_held.iter_mut().chain(&mut self.president) {
            if x == party {
                x.clone_from(heir);
            }
        }
    }
    /// Drop a dissolved party from open business and old tables.
    pub(super) fn forget(&mut self, party: &PartyId) {
        for poll in &mut self.polls {
            poll.shares.retain(|(p, _)| p != party);
        }
        self.lists.retain(|l| !l.includes(party));
        if let Some(c) = &mut self.campaign {
            c.teams.retain(|t| &t.party != party);
        }
        if self.president.as_ref() == Some(party) {
            self.president = None;
        }
    }
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        self.calendar.windows(2).all(|w| w[0].day <= w[1].day)
            && self.calendar.iter().all(|c| c.day > day)
            && self.in_power_since <= day
            && (0..=100).contains(&self.commission)
            && self.polls.len() <= campaign::MAX_POLLS
            && self.results.len() <= HISTORY
            && self
                .campaign
                .as_ref()
                .is_none_or(|c| c.day > day && !c.teams.is_empty())
            && self.challenge.as_ref().is_none_or(|c| c.deadline > day)
            && self.founding.as_ref().is_none_or(|c| c.day > day)
            && self
                .lists
                .iter()
                .all(|l| l.lead != l.partner && l.made <= day)
            && self.dispute.as_ref().is_none_or(|c| c.deadline > day)
    }
}
fn opening_president(id: &CountryId, regime: &Regime, ruling: &PartyId) -> Option<PartyId> {
    match (id.0.as_str(), regime) {
        // The year opens with a president and a prime minister from rival camps.
        ("FRA", Regime::SemiPresidential) => Some("FRA:rpr".into()),
        ("POL", Regime::SemiPresidential) => Some("POL:sld".into()),
        ("IRN", _) => Some("IRN:reform".into()),
        (_, Regime::Presidential | Regime::SemiPresidential) => Some(ruling.clone()),
        _ => None,
    }
}
fn holds(regime: &Regime, office: ElectedOffice, id: &CountryId) -> bool {
    match office {
        ElectedOffice::Presidency => {
            matches!(regime, Regime::Presidential | Regime::SemiPresidential)
                || id.0 == "IRN" && *regime == Regime::Theocracy
        }
        ElectedOffice::Circle => !regime.competitive(),
        ElectedOffice::Regional => regime.competitive(),
        ElectedOffice::Lower => *regime != Regime::Military,
        ElectedOffice::Upper => true,
    }
}
fn civil(year: u16, month: u8, day: u8) -> CampaignDay {
    crate::CivilDate::new(year, month, day)
        .and_then(crate::CivilDate::campaign_day)
        .unwrap_or(CampaignDay::new(0))
}
pub(in crate::strategy) fn years_after(day: CampaignDay, years: u16) -> CampaignDay {
    date(day)
        .parse::<crate::CivilDate>()
        .and_then(|d| d.anniversary(years))
        .and_then(crate::CivilDate::campaign_day)
        .unwrap_or_else(|_| CampaignDay::new(day.units() + u32::from(years) * 365))
}
/// Votes due under a system of rule. A changed system starts a fresh cycle a year on.
fn calendar(id: &CountryId, regime: &Regime, today: CampaignDay, opening: bool) -> Vec<Contest> {
    let decides = decides(id, regime);
    let mut list = vec![];
    for office in ElectedOffice::ALL {
        if !holds(regime, *office, id) {
            continue;
        }
        let known = terms(&id.0).iter().find(|t| t.office == *office);
        let day = match known {
            Some(t) if opening && t.first == NO_DATE => continue,
            Some(t) if opening => civil(t.first.0, t.first.1, t.first.2),
            Some(_) if *office == ElectedOffice::Upper => CampaignDay::new(today.units() + 730),
            _ if *office == ElectedOffice::Upper => continue,
            _ if *office == ElectedOffice::Regional => CampaignDay::new(today.units() + 1095),
            _ if *office == ElectedOffice::Circle => CampaignDay::new(today.units() + 700),
            _ => CampaignDay::new(today.units() + 365),
        };
        if regime.competitive() || known.is_some() || Some(*office) == decides {
            list.push(Contest {
                office: *office,
                day: day.max(CampaignDay::new(today.units() + 1)),
            });
        }
    }
    list.sort_by_key(|c| (c.day, c.office));
    list
}
/// The vote that decides who governs; `None` where no vote does.
pub fn decides(id: &CountryId, regime: &Regime) -> Option<ElectedOffice> {
    match regime {
        Regime::Parliamentary => Some(ElectedOffice::Lower),
        Regime::Presidential => Some(ElectedOffice::Presidency),
        // A president who dominates the cabinet, as against one who shares it.
        Regime::SemiPresidential if matches!(id.0.as_str(), "RUS" | "UKR") => {
            Some(ElectedOffice::Presidency)
        }
        Regime::SemiPresidential => Some(ElectedOffice::Lower),
        _ => None,
    }
}
/// First day a new campaign goes to the polls to choose its government.
pub(crate) fn opening_election(d: &CountryDefinition, today: CampaignDay) -> Option<CampaignDay> {
    let office = decides(&d.id, &d.regime)?;
    calendar(&d.id, &d.regime, today, true)
        .into_iter()
        .find(|c| c.office == office)
        .map(|c| c.day)
}
/// Years between two votes. France shortens its presidency only by the reform itself.
fn term_years(world: &World, id: &CountryId, office: ElectedOffice) -> u16 {
    if office == ElectedOffice::Presidency
        && world.focus_finished_on(id, "fra_quinquennat").is_some()
    {
        return 5;
    }
    terms(&id.0)
        .iter()
        .find(|t| t.office == office)
        .map_or(4, |t| t.years)
}
/// Percent of a house's seats filled at one vote.
fn renewal(id: &CountryId, office: ElectedOffice) -> i32 {
    terms(&id.0)
        .iter()
        .find(|t| t.office == office)
        .map_or(100, |t| t.share)
}
/// Tenths of a percent a party needs before a proportional count gives it seats.
pub fn threshold(id: &CountryId) -> i32 {
    if let Some(kit) = power_kit(&id.0) {
        return kit.threshold;
    }
    match id.0.as_str() {
        "DEU" | "RUS" | "FRA" => 50,
        "ZAF" => 3,
        "BRA" => 15,
        _ => 30,
    }
}
pub(super) type Votes = Vec<(PartyId, i64)>;

pub(super) fn normalise(votes: &mut Votes) {
    let total: i64 = votes.iter().map(|(_, v)| *v).sum::<i64>().max(1);
    for (_, v) in votes.iter_mut() {
        *v = *v * 10_000 / total;
    }
}
/// Vote intention in one region today, in hundredths of a percent, "others" last.
pub(super) fn region_votes(id: &CountryId, p: &Polity, region: usize) -> Votes {
    let here = &regions(&id.0)[region];
    let mut list: Votes = p
        .parties
        .iter()
        .filter(|x| x.standing != PartyStanding::Underground)
        .map(|x| {
            let team = p
                .elections
                .campaign
                .as_ref()
                .and_then(|c| c.teams.iter().find(|t| t.party == x.id));
            let momentum = team.map_or(0, |t| t.momentum);
            let ground = team.map_or(0, |t| t.ground[region]);
            let home = here
                .strong
                .iter()
                .find(|(k, _)| *k == x.id.0)
                .map_or(0, |(_, v)| *v);
            let fit = (x.economy * here.economy + x.society * here.society) / 50 + home;
            let national = i64::from((x.support + momentum).max(1));
            let local = national * i64::from((100 + fit).max(8)) / 10 + i64::from(ground) * 10;
            (x.id.clone(), local.max(1))
        })
        .collect();
    list.push((others(id), i64::from(p.unaligned().max(10)) * 10));
    normalise(&mut list);
    list
}
/// The length of one term, and how long the opening leader already had by 2000. How many
/// terms are allowed is an article of the constitution.
struct TermLimit {
    country: &'static str,
    before_2000: u32,
}
/// As the constitutions in force in 2000 had it: the United States by its
/// 22nd Amendment, Brazil by article 14 as amended in 1997, Russia by article 81 of 1993,
/// South Africa by section 88 of 1996 and Ukraine by article 103 of 1996. Leaders took
/// office on 20 January 1993, 1 January 1995, 31 December 1999, 14 June 1999 and
/// 19 July 1994. South Korea allows one term of five years by its
/// constitution of 1987; its president took office on 25 February 1998.
const TERM_LIMITS: [TermLimit; 6] = [
    TermLimit {
        country: "USA",
        before_2000: 2537,
    },
    TermLimit {
        country: "BRA",
        before_2000: 1826,
    },
    TermLimit {
        country: "RUS",
        before_2000: 1,
    },
    TermLimit {
        country: "ZAF",
        before_2000: 201,
    },
    TermLimit {
        country: "UKR",
        before_2000: 1992,
    },
    TermLimit {
        country: "KOR",
        before_2000: 675,
    },
];
impl World {
    pub fn elections_of(&self, id: &CountryId) -> Option<&ElectionState> {
        Some(&self.politics_of(id)?.elections)
    }
    pub fn vote_regions(&self, id: &CountryId) -> &'static [VoteRegion] {
        regions(&id.0)
    }
    /// How this country turns votes into seats under the law in force.
    pub fn ballot_system(&self, id: &CountryId) -> BallotSystem {
        if self.law_in_force(id, LawCategory::Ballot) == Statute::ProportionalBallot {
            return BallotSystem::Proportional;
        }
        if let Some(kit) = power_kit(&id.0) {
            return kit.ballot;
        }
        match id.0.as_str() {
            "GBR" | "USA" | "IND" => BallotSystem::FirstPastThePost,
            "FRA" => BallotSystem::TwoRound,
            "RUS" | "JPN" | "DEU" => BallotSystem::Mixed,
            _ => BallotSystem::Proportional,
        }
    }
    pub fn deciding_office(&self, id: &CountryId) -> Option<ElectedOffice> {
        decides(id, &self.politics_of(id)?.regime)
    }
    /// Vote intention in one region today, in hundredths of a percent, "others" last.
    pub fn regional_vote(&self, id: &CountryId, region: usize) -> Votes {
        region_votes(id, self.polity(id), region)
    }
    fn national(&self, id: &CountryId, by_region: &[Votes]) -> Votes {
        let list = regions(&id.0);
        let mut sum: Votes = by_region[0].iter().map(|(p, _)| (p.clone(), 0)).collect();
        for (votes, r) in by_region.iter().zip(list) {
            for (total, (_, v)) in sum.iter_mut().zip(votes) {
                total.1 += v * i64::from(r.weight);
            }
        }
        normalise(&mut sum);
        sum
    }
    /// Votes as the ballot paper shows them, with joint lists counted as one.
    fn pooled(&self, id: &CountryId, votes: &Votes, lists: &[JointList]) -> Votes {
        let p = self.polity(id);
        let mut votes = votes.clone();
        for l in lists {
            let (Some(a), Some(b)) = (p.party(&l.lead), p.party(&l.partner)) else {
                continue;
            };
            let carry = i64::from(list_carry(a, b));
            let Some(from) = votes.iter().position(|(x, _)| *x == l.partner) else {
                continue;
            };
            let all = std::mem::take(&mut votes[from].1);
            let kept = all * carry / 100;
            for (x, v) in &mut votes {
                if *x == l.lead {
                    *v += kept;
                } else if *x == others(id) {
                    *v += all - kept;
                }
            }
        }
        votes
    }
    /// Seats a set of regional votes would give in a house of this size.
    fn seats_for(
        &self,
        id: &CountryId,
        size: i32,
        by_region: &[Votes],
        lists: &[JointList],
    ) -> Vec<Bench> {
        if lists.is_empty() {
            return self.seats_apart(id, size, by_region);
        }
        let joint: Vec<Votes> = by_region
            .iter()
            .map(|v| self.pooled(id, v, lists))
            .collect();
        let apart = self.national(id, by_region);
        let of = |x: &PartyId| apart.iter().find(|(p, _)| p == x).map_or(0, |(_, v)| *v);
        let mut won = self.seats_apart(id, size, &joint);
        // Partners share the seats of the list as they share its votes.
        for l in lists {
            let Some(b) = won.iter_mut().find(|b| b.party == l.lead) else {
                continue;
            };
            let split = chambers::apportion(b.seats, &[of(&l.lead), of(&l.partner)]);
            b.seats = split[0];
            won.push(Bench {
                party: l.partner.clone(),
                seats: split[1],
            });
        }
        won.retain(|b| b.seats > 0);
        won.sort_by(|a, b| b.seats.cmp(&a.seats).then_with(|| a.party.cmp(&b.party)));
        won
    }
    fn seats_apart(&self, id: &CountryId, size: i32, by_region: &[Votes]) -> Vec<Bench> {
        let system = self.ballot_system(id);
        let direct = match system {
            BallotSystem::Proportional => 0,
            BallotSystem::Mixed if id.0 == "DEU" => 0,
            BallotSystem::Mixed => size * 3 / 5,
            _ => size,
        };
        let mut seats: BTreeMap<PartyId, i32> = BTreeMap::new();
        let mut give = |list: Vec<Bench>| {
            for b in list {
                *seats.entry(b.party).or_default() += b.seats;
            }
        };
        if direct > 0 {
            let weights: Vec<i64> = regions(&id.0).iter().map(|r| i64::from(r.weight)).collect();
            let sizes = chambers::apportion(direct, &weights);
            for (votes, n) in by_region.iter().zip(sizes) {
                let runoff: Vec<(PartyId, i64)> = votes
                    .iter()
                    .map(|(party, v)| {
                        let v = if system == BallotSystem::TwoRound {
                            // Neighbours stand down for each other in the second round.
                            v + self.transfers(id, party, votes) / 3
                        } else {
                            *v
                        };
                        let v = v / 10;
                        // Leading everywhere counts for more than being liked everywhere.
                        let w = v * v * (v + 120) / 1_000;
                        (party.clone(), if party == &others(id) { w / 3 } else { w })
                    })
                    .collect();
                give(chambers::benches(n, &runoff));
            }
        }
        if size > direct {
            let bar = i64::from(threshold(id)) * 10;
            let mut list: Votes = self
                .national(id, by_region)
                .into_iter()
                .filter(|(party, v)| *v >= bar && party != &others(id))
                .collect();
            if list.is_empty() {
                list = self.national(id, by_region);
            }
            give(chambers::benches(size - direct, &list));
        }
        let list: Vec<(PartyId, i64)> = seats.into_iter().map(|(p, n)| (p, i64::from(n))).collect();
        chambers::benches(size, &list)
    }
    /// Votes a party could expect from allies who drop out.
    fn transfers(&self, id: &CountryId, party: &PartyId, votes: &Votes) -> i64 {
        let p = self.polity(id);
        let Some(me) = p.party(party) else { return 0 };
        votes
            .iter()
            .filter(|(o, _)| o != party)
            .filter_map(|(o, v)| Some((p.party(o)?, v)))
            .filter(|(o, _)| me.closeness(o) >= 72)
            .map(|(_, v)| *v)
            .sum()
    }
    /// Everything the polls would produce today, without the luck of the night.
    pub fn projected_seats(&self, id: &CountryId) -> Vec<Bench> {
        self.elections_of(id)
            .map_or_else(Vec::new, |e| self.projected_with(id, &e.lists))
    }
    pub(super) fn projected_with(&self, id: &CountryId, lists: &[JointList]) -> Vec<Bench> {
        let Some(house) = self
            .politics_of(id)
            .and_then(|p| p.chambers.iter().find(|c| c.kind == ChamberKind::Lower))
        else {
            return vec![];
        };
        let votes: Vec<Votes> = (0..regions(&id.0).len())
            .map(|r| self.regional_vote(id, r))
            .collect();
        self.seats_for(id, house.seats, &votes, lists)
    }
    /// National vote intention in tenths of a percent, listed parties only.
    pub fn national_vote(&self, id: &CountryId) -> Vec<(PartyId, i32)> {
        let votes: Vec<Votes> = (0..regions(&id.0).len())
            .map(|r| self.regional_vote(id, r))
            .collect();
        self.national(id, &votes)
            .into_iter()
            .filter(|(p, _)| p != &others(id))
            .map(|(p, v)| (p, (v / 10) as i32))
            .collect()
    }
    pub fn expected_turnout(&self, id: &CountryId) -> i32 {
        let p = self.polity(id);
        let base = match id.0.as_str() {
            "USA" => 54,
            "ZAF" | "BRA" | "DEU" => 78,
            "IND" | "GBR" => 60,
            _ => power_kit(&id.0).map_or(64, |kit| kit.turnout),
        };
        let mut lead: Vec<i32> = self.national_vote(id).into_iter().map(|(_, v)| v).collect();
        lead.sort_unstable_by_key(|v| std::cmp::Reverse(*v));
        let close = lead.first().copied().unwrap_or(0) - lead.get(1).copied().unwrap_or(0) < 40;
        (base + if close { 5 } else { 0 } + (p.legitimacy - 50) / 6).clamp(25, 92)
    }
    // ---- Daily business ---------------------------------------------------------------

    /// Keep the calendar in step with the date the older engine holds.
    pub(in crate::strategy) fn sync_calendar(&mut self, id: &CountryId) {
        let Some(office) = self.deciding_office(id) else {
            return;
        };
        let Some(day) = self.countries[id].next_election else {
            return;
        };
        let e = &mut self.polity_mut(id).elections;
        match e.calendar.iter_mut().find(|c| c.office == office) {
            Some(c) => c.day = day,
            None => e.calendar.push(Contest { office, day }),
        }
        e.calendar.sort_by_key(|c| (c.day, c.office));
        if let Some(c) = &mut e.campaign
            && c.offices.contains(&office)
            && c.day != day
        {
            c.day = day;
        }
    }
    pub(super) fn restart_calendar(&mut self, content: &Content, id: &CountryId) {
        let today = self.day;
        let regime = self.polity(id).regime.clone();
        let ruling = self.countries[id].ruling_party.clone();
        {
            let p = self.polity_mut(id);
            let e = &mut p.elections;
            e.calendar = calendar(id, &regime, today, false);
            e.president = opening_president(id, &regime, &ruling).map(|_| ruling);
            e.campaign = None;
            e.formation = None;
            e.dispute = None;
            e.challenge = None;
            e.gathering = None;
            e.founding = None;
            e.lists.clear();
            e.in_power_since = today;
            if let Some(d) = content.country(id) {
                chambers::convene(d, p);
            }
        }
        self.review_standing(id);
        if regime.competitive() {
            self.ensure_rivals(id);
            self.share_seats(id);
        }
        let held = regional::opening_regions(id, self.polity(id));
        self.polity_mut(id).elections.regions_held = held;
        self.sync_calendar(id);
    }
    pub(super) fn elections_daily(&mut self, content: &Content, id: &CountryId) {
        self.sync_calendar(id);
        let today = self.day;
        // Votes that do not choose the government are counted here.
        let due: Vec<ElectedOffice> = self
            .polity(id)
            .elections
            .calendar
            .iter()
            .filter(|c| c.day <= today)
            .map(|c| c.office)
            .collect();
        for office in due {
            if office == ElectedOffice::Regional {
                self.hold_regional(content, id);
            } else if office == ElectedOffice::Circle || !self.polity(id).regime.competitive() {
                self.hold_gathering(content, id, office);
            } else {
                self.count_office(content, id, office);
            }
            self.schedule_next(id, office);
        }
        if self
            .polity(id)
            .elections
            .campaign
            .as_ref()
            .is_some_and(|c| c.day <= today)
        {
            self.close_campaign(id);
        }
        self.open_campaign(content, id);
        self.campaign_daily(id);
        self.settle_challenge(id);
        self.settle_election_dispute(id);
        self.confidence_crisis(id);
    }
    /// The constitution first; the calendar where it is silent.
    fn term_in_force(&self, id: &CountryId, office: ElectedOffice) -> u16 {
        self.written_term(id, office)
            .unwrap_or_else(|| term_years(self, id, office))
    }
    fn schedule_next(&mut self, id: &CountryId, office: ElectedOffice) {
        let next = years_after(self.day, self.term_in_force(id, office));
        let e = &mut self.polity_mut(id).elections;
        for c in &mut e.calendar {
            if c.office == office {
                c.day = next;
            }
        }
        e.calendar.sort_by_key(|c| (c.day, c.office));
    }
    /// Date of the next deciding vote after one held today.
    pub(crate) fn next_term(&self, id: &CountryId) -> Option<CampaignDay> {
        let office = self.deciding_office(id)?;
        Some(years_after(self.day, self.term_in_force(id, office)))
    }

    // ---- The count ------------------------------------------------------------------

    /// Count the vote that decides the government. Called by the election engine on the day.
    pub(crate) fn hold_deciding_election(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> Result<(), String> {
        let Some(office) = self.deciding_office(id) else {
            return Ok(());
        };
        let today = self.day;
        self.ensure_rivals(id);
        // Houses renewed on the same day are counted first, so the winner meets them.
        for other in [ElectedOffice::Lower, ElectedOffice::Upper] {
            let due = self.polity(id).elections.next(other) == Some(today);
            if other != office && due {
                self.count_office(content, id, other);
                self.schedule_next(id, other);
            }
        }
        let winner = self.count_office(content, id, office);
        let formed = self.after_the_count(content, id, office, &winner);
        // Lists last for one election; talks remember who stood together.
        if self.polity(id).elections.formation.is_none() {
            self.polity_mut(id).elections.lists.clear();
        }
        self.close_campaign(id);
        formed
    }
    /// Count one office, publish the result and return the winner.
    fn count_office(
        &mut self,
        content: &Content,
        id: &CountryId,
        office: ElectedOffice,
    ) -> PartyId {
        let list = regions(&id.0);
        let ruling = self.countries[id].ruling_party.clone();
        let deciding = self.deciding_office(id) == Some(office);
        let stolen = if deciding { self.fraud_gain(id) } else { 0 };
        // Late deciders swing together a little and region by region a little more.
        let swing: BTreeMap<PartyId, i64> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| {
                let key = format!("night:{}:{}", office as u8, x.id.0);
                let luck = i64::from(self.roll(&key, 13) + self.roll(&format!("{key}:b"), 13) - 12);
                (x.id.clone(), 100 + luck)
            })
            .collect();
        let mut by_region: Vec<Votes> = vec![];
        for r in 0..list.len() {
            let mut votes = self.regional_vote(id, r);
            for (party, v) in &mut votes {
                let local =
                    i64::from(self.roll(&format!("night:{}:{r}:{}", office as u8, party.0), 9) - 4);
                *v = *v * (swing.get(party).copied().unwrap_or(100) + local) / 100;
                if office == ElectedOffice::Upper {
                    // Second-order votes punish whoever governs.
                    if *party == ruling {
                        *v = *v * 93 / 100;
                    }
                }
            }
            normalise(&mut votes);
            by_region.push(votes);
        }
        let honest = self.national(id, &by_region);
        if stolen > 0 {
            for votes in &mut by_region {
                for (party, v) in votes.iter_mut() {
                    if *party == ruling {
                        *v += i64::from(stolen) * 10;
                    }
                }
                normalise(votes);
            }
        }
        let national = self.national(id, &by_region);
        let turnout = (self.expected_turnout(id) + self.roll(&format!("turnout:{}", id.0), 7)
            - 3
            - match office {
                ElectedOffice::Upper => 14,
                ElectedOffice::Lower if !deciding => 8,
                _ => 0,
            }
            + stolen / 12)
            .clamp(18, 97);
        let exit_poll: Vec<(PartyId, i32)> = honest
            .iter()
            .filter(|(p, _)| p != &others(id))
            .map(|(p, v)| {
                let miss = self.roll(&format!("exit:{}", p.0), 21) - 10;
                (p.clone(), ((*v / 10) as i32 + miss).max(0))
            })
            .collect();
        let kind = if office == ElectedOffice::Upper {
            ChamberKind::Upper
        } else {
            ChamberKind::Lower
        };
        let house = self
            .polity(id)
            .chambers
            .iter()
            .position(|c| c.kind == kind)
            .filter(|_| office != ElectedOffice::Presidency);
        let (mut before, mut after) = (vec![], vec![]);
        if let Some(i) = house {
            let c = &self.polity(id).chambers[i];
            before = c.benches.clone();
            let size = c.seats;
            // A list is agreed for the vote that decides the government and its house.
            let lists: &[JointList] = match office {
                ElectedOffice::Lower => &self.polity(id).elections.lists,
                _ => &[],
            };
            let fresh = self.seats_for(id, size, &by_region, lists);
            let share = i64::from(renewal(id, office));
            let mut mix: BTreeMap<PartyId, i64> = BTreeMap::new();
            if share < 100 {
                for b in &before {
                    *mix.entry(b.party.clone()).or_default() += i64::from(b.seats) * (100 - share);
                }
            }
            for b in &fresh {
                *mix.entry(b.party.clone()).or_default() += i64::from(b.seats) * share;
            }
            let mix: Vec<(PartyId, i64)> = mix.into_iter().collect();
            after = chambers::benches(size, &mix);
            self.polity_mut(id).chambers[i].benches = after.clone();
            if office == ElectedOffice::Lower {
                self.share_seats(id);
            }
        }
        let mut votes: Vec<(PartyId, i32)> = national
            .iter()
            .filter(|(p, _)| p != &others(id))
            .map(|(p, v)| (p.clone(), (*v / 10) as i32))
            .collect();
        votes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let (winner, decider) = match office {
            ElectedOffice::Presidency => {
                let lists = &self.polity(id).elections.lists;
                let joint: Vec<Votes> = by_region
                    .iter()
                    .map(|v| self.pooled(id, v, lists))
                    .collect();
                let mut first: Vec<(PartyId, i32)> = self
                    .national(id, &joint)
                    .into_iter()
                    .filter(|(p, _)| p != &others(id))
                    .map(|(p, v)| (p, (v / 10) as i32))
                    .collect();
                first.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                self.choose_president(id, &first, &joint)
            }
            _ => {
                let lists = &self.polity(id).elections.lists;
                let bloc = |b: &Bench| {
                    let friend = lists.iter().find(|l| l.lead == b.party);
                    b.seats
                        + friend.map_or(0, |l| {
                            after
                                .iter()
                                .find(|o| o.party == l.partner)
                                .map_or(0, |o| o.seats)
                        })
                };
                let first = after
                    .iter()
                    .filter(|b| b.party != others(id))
                    .max_by(|a, b| bloc(a).cmp(&bloc(b)).then_with(|| b.party.cmp(&a.party)));
                (
                    first.map_or_else(|| votes[0].0.clone(), |b| b.party.clone()),
                    None,
                )
            }
        };
        let result = ElectionResult {
            day: self.day,
            office,
            turnout,
            votes: votes.clone(),
            before,
            after,
            regions: by_region
                .iter()
                .map(|v| {
                    v.iter()
                        .filter(|(p, _)| p != &others(id))
                        .max_by_key(|(p, v)| (*v, std::cmp::Reverse(p)))
                        .map(|(p, v)| (p.clone(), (*v / 10) as i32))
                        .expect("a party on the ballot")
                })
                .collect(),
            exit_poll,
            winner: winner.clone(),
            decider,
            trusted: stolen == 0,
        };
        self.publish_result(content, id, result);
        // What a campaign wins lasts a while; the rest evaporates overnight.
        let p = self.polity_mut(id);
        if deciding {
            for x in &mut p.parties {
                // Stolen votes change the result, not anybody's mind.
                let polled = honest
                    .iter()
                    .find(|(v, _)| *v == x.id)
                    .map_or(0, |(_, v)| (*v / 10) as i32);
                x.support = (x.support + (polled - x.support) / 2).clamp(2, 900);
            }
        }
        if office == ElectedOffice::Presidency {
            p.elections.president = Some(winner.clone());
        }
        winner
    }
    /// First round, runoff or electoral college.
    fn choose_president(
        &self,
        id: &CountryId,
        votes: &[(PartyId, i32)],
        by_region: &[Votes],
    ) -> (PartyId, Option<(PartyId, i32, PartyId, i32)>) {
        let (a, b) = (votes[0].clone(), votes.get(1).cloned());
        let Some(b) = b else { return (a.0, None) };
        if id.0 == "USA" {
            // Each region stands for many states, so the leader takes most, not all.
            let weights: Vec<i64> = regions(&id.0).iter().map(|r| i64::from(r.weight)).collect();
            let mut tally: BTreeMap<PartyId, i32> = BTreeMap::new();
            for (votes, n) in by_region.iter().zip(chambers::apportion(538, &weights)) {
                let steep: Vec<(PartyId, i64)> = votes
                    .iter()
                    .map(|(p, v)| (p.clone(), (v / 100).pow(6)))
                    .collect();
                for s in chambers::benches(n, &steep) {
                    *tally.entry(s.party).or_default() += s.seats;
                }
            }
            let mut list: Vec<(PartyId, i32)> = tally.into_iter().collect();
            list.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
            let (first, second) = (list[0].clone(), list.get(1).cloned().unwrap_or((b.0, 0)));
            return (
                first.0.clone(),
                Some((first.0, first.1, second.0, second.1)),
            );
        }
        if a.1 >= 500 {
            return (a.0, None);
        }
        let p = self.polity(id);
        let mut split = [i64::from(a.1), i64::from(b.1)];
        for (party, v) in &votes[2..] {
            let near = |x: &PartyId| {
                let (Some(x), Some(o)) = (p.party(x), p.party(party)) else {
                    return 50;
                };
                i64::from(x.closeness(o)).pow(3) / 1_000
            };
            let (x, y) = (near(&a.0), near(&b.0));
            split[0] += i64::from(*v) * x / (x + y).max(1);
            split[1] += i64::from(*v) * y / (x + y).max(1);
        }
        let share = (split[0] * 1000 / (split[0] + split[1]).max(1)) as i32
            + self.roll(&format!("runoff:{}", id.0), 21)
            - 10;
        let (first, second) = ((a.0, share), (b.0, 1000 - share));
        let (w, l) = if first.1 >= 500 {
            (first, second)
        } else {
            (second, first)
        };
        (w.0.clone(), Some((w.0, w.1, l.0, l.1)))
    }
    pub(super) fn publish_result(&mut self, content: &Content, id: &CountryId, r: ElectionResult) {
        let name = self.party_name(content, id, &r.winner);
        let place = super::super::views::name(content, id);
        let text = match r.office {
            ElectedOffice::Presidency => {
                format!("{name} wins the presidency on a turnout of {}%.", r.turnout)
            }
            ElectedOffice::Regional => format!("The regions vote. {name} leads overall."),
            office => {
                let house = self
                    .polity(id)
                    .chambers
                    .iter()
                    .find(|c| {
                        c.kind
                            == if office == ElectedOffice::Upper {
                                ChamberKind::Upper
                            } else {
                                ChamberKind::Lower
                            }
                    })
                    .map_or_else(|| "assembly".into(), |c| c.name.clone());
                let seats = r
                    .after
                    .iter()
                    .find(|b| b.party == r.winner)
                    .map_or(0, |b| b.seats);
                let turnout = r.turnout;
                if r.votes.len() == 1 && !r.trusted {
                    format!(
                        "{house}: the only list is declared elected. Turnout is given as {turnout}%."
                    )
                } else {
                    format!("{house}: {name} comes first with {seats} seats. Turnout {turnout}%.")
                }
            }
        };
        // Where the vote decides nothing, the result is a notice on page four.
        let decides = self.polity(id).regime.competitive();
        self.record_politics(id, decides, text);
        if decides && r.office != ElectedOffice::Regional {
            self.world_politics(id, &format!("{place} votes. {name} comes first."));
        }
        let results = &mut self.polity_mut(id).elections.results;
        results.push(r);
        if results.len() > HISTORY {
            results.remove(0);
        }
    }
    /// Fill every elected house by the same shares, the lower one with its new size.
    pub(in crate::strategy) fn seat_houses(
        &mut self,
        id: &CountryId,
        lower: Option<i32>,
        shares: &[(PartyId, i64)],
    ) {
        for c in &mut self.polity_mut(id).chambers {
            if c.kind == ChamberKind::Lower {
                c.seats = lower.unwrap_or(c.seats);
            }
            c.benches = chambers::benches(c.seats, shares);
        }
    }
    /// Publish the lower house as the hundred-seat summary the older rules read.
    pub(in crate::strategy) fn share_seats(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let list: Vec<(PartyId, i64)> = p
            .parties
            .iter()
            .map(|x| {
                let seats = p
                    .chambers
                    .iter()
                    .find(|c| c.kind == ChamberKind::Lower)
                    .map_or(0, |c| c.seats_of(&x.id));
                (x.id.clone(), i64::from(seats))
            })
            .collect();
        if list.iter().all(|(_, n)| *n == 0) {
            // No house, or one of independents only: the table names the ruling party.
            let c = &mut **self.countries.get_mut(id).expect("country");
            c.seats.values_mut().for_each(|v| *v = 0);
            c.seats.insert(c.ruling_party.clone(), 100);
            return;
        }
        let weights: Vec<i64> = list.iter().map(|(_, n)| *n).collect();
        let shares = chambers::apportion(100, &weights);
        let seats = &mut self.countries.get_mut(id).expect("country").seats;
        for v in seats.values_mut() {
            *v = 0;
        }
        for ((party, _), n) in list.into_iter().zip(shares) {
            seats.insert(party, n as u16);
        }
    }
    /// Percent of the lower house behind a set of parties.
    pub fn house_share(&self, id: &CountryId, parties: &[PartyId]) -> i32 {
        self.politics_of(id)
            .and_then(|p| p.chambers.iter().find(|c| c.kind == ChamberKind::Lower))
            .map_or(0, |c| {
                parties.iter().map(|x| c.seats_of(x)).sum::<i32>() * 100 / c.seats.max(1)
            })
    }
    pub fn has_majority(&self, id: &CountryId, parties: &[PartyId]) -> bool {
        self.politics_of(id)
            .and_then(|p| p.chambers.iter().find(|c| c.kind == ChamberKind::Lower))
            .is_some_and(|c| parties.iter().map(|x| c.seats_of(x)).sum::<i32>() >= c.majority())
    }

    // ---- Forming a government --------------------------------------------------------

    fn after_the_count(
        &mut self,
        content: &Content,
        id: &CountryId,
        office: ElectedOffice,
        winner: &PartyId,
    ) -> Result<(), String> {
        self.judge_the_count(content, id);
        if office == ElectedOffice::Presidency {
            // Friendly benches support the president; the rest is opposition.
            let partners = self.natural_allies(id, winner);
            return self.install_government(content, id, winner, partners);
        }
        let current = self.countries[id].coalition.clone();
        let ruling = self.countries[id].ruling_party.clone();
        if let Some(l) = self.joint_list(id, winner) {
            let partner = l.other(winner).clone();
            if self.has_majority(id, &[winner.clone(), partner.clone()]) {
                return self.install_government(content, id, winner, vec![partner]);
            }
        }
        if self.has_majority(id, std::slice::from_ref(winner)) {
            let partners = if *winner == ruling {
                current.iter().filter(|p| *p != winner).cloned().collect()
            } else {
                vec![]
            };
            return self.install_government(content, id, winner, partners);
        }
        if *winner == ruling && self.has_majority(id, &current) {
            let partners = current.into_iter().filter(|p| p != winner).collect();
            return self.install_government(content, id, winner, partners);
        }
        let own = *winner == ruling;
        let days = if own { FORMATION_DAYS } else { 21 };
        let deadline = CampaignDay::new(self.day.units() + days);
        self.polity_mut(id).elections.formation = Some(CoalitionTalks {
            since: self.day,
            deadline,
            lead: winner.clone(),
            partners: vec![],
            refused: vec![],
            settled: false,
        });
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.legislative_support = c.legislative_support.min(48);
        let name = self.party_name(content, id, winner);
        self.record_politics(
            id,
            true,
            format!(
                "Nobody has a majority. {name} opens talks while the old cabinet stays in office."
            ),
        );
        Ok(())
    }
    pub(in crate::strategy) fn natural_allies(
        &self,
        id: &CountryId,
        lead: &PartyId,
    ) -> Vec<PartyId> {
        let p = self.polity(id);
        let Some(me) = p.party(lead) else {
            return vec![];
        };
        p.parties
            .iter()
            .filter(|x| &x.id != lead)
            .filter(|x| {
                me.closeness(x) >= 80
                    || self.joint_list(id, lead).is_some_and(|l| l.includes(&x.id))
            })
            .map(|x| x.id.clone())
            .collect()
    }
    /// Why a party would or would not join a government led by another.
    pub fn partner_reasons(&self, id: &CountryId, lead: &PartyId, partner: &PartyId) -> Reasons {
        let p = self.polity(id);
        let (Some(a), Some(b)) = (p.party(lead), p.party(partner)) else {
            return vec![];
        };
        let c = &self.countries[id];
        let mut t: Reasons = vec![
            ("Interest in ministries".into(), 24),
            ("Common ground".into(), a.closeness(b) - 50),
        ];
        if c.coalition.contains(lead) && c.coalition.contains(partner) {
            t.push(("Governed together before".into(), 18));
        }
        if self
            .joint_list(id, lead)
            .is_some_and(|l| l.includes(partner))
        {
            t.push(("Stood on one list".into(), 40));
        }
        if b.support > a.support {
            t.push(("Would rather lead".into(), -22));
        }
        let rivals = p.elections.campaign.as_ref().is_some_and(|c| {
            c.teams
                .iter()
                .any(|t| t.party == *lead && t.tone == Tone::Attack)
        });
        if rivals {
            t.push(("Bitter campaign".into(), -10));
        }
        if self.house_share(id, std::slice::from_ref(lead)) >= 42 {
            t.push(("Few other options".into(), 10));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn partner_odds(&self, id: &CountryId, lead: &PartyId, partner: &PartyId) -> i32 {
        total(&self.partner_reasons(id, lead, partner)).clamp(3, 95)
    }
    /// Ask one party into the government under discussion.
    pub(super) fn approach(&mut self, id: &CountryId, partner: &PartyId) -> bool {
        let Some(f) = self.polity(id).elections.formation.clone() else {
            return false;
        };
        let odds = self.partner_odds(id, &f.lead, partner);
        let yes = self.roll(&format!("partner:{}", partner.0), 100) < odds;
        let mut list = f.partners.clone();
        if yes {
            list.push(partner.clone());
        }
        let mut whole = list.clone();
        whole.push(f.lead.clone());
        let settled = self.has_majority(id, &whole);
        let f = self
            .polity_mut(id)
            .elections
            .formation
            .as_mut()
            .expect("talks");
        f.partners = list;
        f.settled = settled;
        if !yes {
            f.refused.push(partner.clone());
        }
        yes
    }
    /// Called by the daily settlement so that cabinets change with every other office.
    pub(crate) fn form_government(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> Result<(), String> {
        self.hold_founding(content, id)?;
        self.hand_over_office(content, id)?;
        let Some(f) = self.polity(id).elections.formation.clone() else {
            return Ok(());
        };
        let own = f.lead == self.countries[id].ruling_party && id == &self.player;
        let today = self.day;
        if !f.settled && (!own || f.deadline <= today) {
            // Other party leaders make one call every few days.
            if f.deadline > today && !(today.units() - f.since.units()).is_multiple_of(5) {
                return Ok(());
            }
            loop {
                let next = {
                    let p = self.polity(id);
                    let f = p.elections.formation.as_ref().expect("talks");
                    let me = p.party(&f.lead);
                    p.parties
                        .iter()
                        .filter(|x| {
                            x.id != f.lead
                                && !f.partners.contains(&x.id)
                                && !f.refused.contains(&x.id)
                                && self.house_share(id, std::slice::from_ref(&x.id)) >= 2
                        })
                        .max_by_key(|x| {
                            (me.map_or(0, |m| m.closeness(x)), std::cmp::Reverse(&x.id))
                        })
                        .map(|x| x.id.clone())
                };
                let Some(next) = next else { break };
                self.approach(id, &next);
                let f = self.polity(id).elections.formation.as_ref().expect("talks");
                if f.settled || f.deadline > today {
                    break;
                }
            }
        }
        let f = self.polity(id).elections.formation.clone().expect("talks");
        if !f.settled && f.deadline > today {
            return Ok(());
        }
        self.polity_mut(id).elections.formation = None;
        self.polity_mut(id).elections.lists.clear();
        if !f.settled {
            self.record_politics(
                id,
                true,
                "Talks fail. A minority government will have to seek support for each vote.".into(),
            );
        }
        self.install_government(content, id, &f.lead, f.partners)?;
        self.sync_electoral_mandate(content, id);
        self.sync_executive_identity(content, id)
    }
    /// Put a government in office, or confirm the one that is there.
    pub(in crate::strategy) fn install_government(
        &mut self,
        content: &Content,
        id: &CountryId,
        lead: &PartyId,
        partners: Vec<PartyId>,
    ) -> Result<(), String> {
        let day = self.day;
        let mut coalition = vec![lead.clone()];
        for p in partners {
            if !coalition.contains(&p) {
                coalition.push(p);
            }
        }
        let share = self.house_share(id, &coalition);
        let changed = self.countries[id].ruling_party != *lead;
        let name = self.party_name(content, id, lead);
        let next = self.countries[id]
            .government_number
            .checked_add(1)
            .ok_or("Government identity exhausted")?;
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.coalition = coalition;
        c.legislative_support = share;
        c.confidence_crises = 0;
        if !changed {
            let elected = president_elect(id, next.0).is_some();
            let text = if elected || self.term_is_up(id) {
                let c = &mut **self.countries.get_mut(id).expect("country");
                let leaving = c.executive.clone();
                c.government_number = next;
                c.replace_generated_executive(
                    content,
                    format!("{name} cabinet {next}"),
                    ExecutiveBodyKind::Cabinet,
                    Some(lead.clone()),
                    None,
                    day,
                )?;
                format!(
                    "{name} stays in office with {share}% of the chamber. The constitution allows {leaving} no further term: {} takes over.",
                    c.executive
                )
            } else {
                format!("{name} stays in office with {share}% of the chamber.")
            };
            self.due_pledges(id, lead);
            self.record_politics(id, true, text);
            return Ok(());
        }
        c.ruling_party = lead.clone();
        c.government_number = next;
        c.replace_generated_executive(
            content,
            format!("{name} cabinet {next}"),
            ExecutiveBodyKind::Cabinet,
            Some(lead.clone()),
            None,
            day,
        )?;
        // A new government gets a hearing, not a blank cheque.
        c.approval = 55;
        for h in &mut c.households {
            h.approval = 55;
        }
        let me = id == &self.player;
        let n = self.nation_mut(id);
        // Half-finished deals leave with the ministers who made them.
        let lost = n.influence / 5;
        n.influence -= lost;
        let e = &mut self.polity_mut(id).elections;
        e.in_power_since = day;
        e.challenge = None;
        self.due_pledges(id, lead);
        let losers: Vec<PartyId> = self
            .polity(id)
            .parties
            .iter()
            .filter(|x| x.id != *lead)
            .map(|x| x.id.clone())
            .collect();
        for party in losers {
            if let Some(x) = self.polity_mut(id).party_mut(&party) {
                x.pledges.clear();
                x.cohesion = (x.cohesion - 6).max(0);
            }
        }
        if me {
            self.record_politics(
                id,
                true,
                format!(
                    "{name} forms the new government and you now govern through it. Its promises are yours; {} influence left with the old ministers.",
                    lost / 100
                ),
            );
        }
        Ok(())
    }
    /// Whether the head of government has served every term the constitution allows.
    fn term_is_up(&self, id: &CountryId) -> bool {
        let Some(b) = self.basic_law(id) else {
            return false;
        };
        let terms = match b.provision(Article::TermLimit) {
            Provision::OneTerm => 1,
            Provision::TwoInRow | Provision::TwoTerms => 2,
            _ => return false,
        };
        if !b.has(Provision::Governing) {
            return false;
        }
        let known = TERM_LIMITS.iter().find(|l| l.country == id.0);
        let years = b.provision(Article::TermLength).term_years().unwrap_or(5);
        let days = terms * u32::from(years) * 1461 / 4;
        let c = &self.countries[id];
        let Some(office) = &c.executive_identity else {
            return false;
        };
        let served = self.day.units().saturating_sub(office.holder_since.units());
        let before = if office.holder_since == CampaignDay::new(0) {
            let table = || served_before_2000(id, years);
            known.map(|l| l.before_2000).or_else(table).unwrap_or(0)
        } else {
            0
        };
        // Elections come a little before a term is full.
        self.polity(id).regime.competitive() && served + before + 365 >= days
    }
    /// Election promises become obligations on the day a party takes office.
    fn due_pledges(&mut self, id: &CountryId, lead: &PartyId) {
        let due = CampaignDay::new(self.day.units() + PLEDGE_DAYS);
        if let Some(x) = self.polity_mut(id).party_mut(lead) {
            for g in &mut x.pledges {
                g.due.get_or_insert(due);
            }
        }
    }

    // ---- Confidence and disputes ---------------------------------------------------------

    pub fn confidence_reasons(&self, id: &CountryId) -> Reasons {
        let c = &self.countries[id];
        let share = self.house_share(id, &c.coalition);
        let own = self.own_party(id);
        let mut t: Reasons = vec![
            ("Even chances in the chamber".into(), 50),
            (
                "Seats behind the government".into(),
                ((share - 50) * 5).clamp(-45, 45),
            ),
            (
                "Discipline in the governing party".into(),
                own.map_or(0, |x| (x.cohesion - 50) / 2),
            ),
            (
                "Mood in the chamber".into(),
                (c.legislative_support - 50) / 2,
            ),
        ];
        if self
            .polity(id)
            .elections
            .next(ElectedOffice::Lower)
            .is_some_and(|d| d.units() - self.day.units().min(d.units()) > 500)
        {
            t.push(("Members fear an early election".into(), 14));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn confidence_odds(&self, id: &CountryId) -> i32 {
        total(&self.confidence_reasons(id)).clamp(3, 97)
    }
    /// Three bad months in the chamber lead to a vote of confidence, not straight to the polls.
    fn confidence_crisis(&mut self, id: &CountryId) {
        if self.countries[id].confidence_crises < 3
            || self.polity(id).regime != Regime::Parliamentary
            || self.polity(id).elections.formation.is_some()
            || self.polity(id).elections.campaign.is_some()
        {
            return;
        }
        self.countries
            .get_mut(id)
            .expect("country")
            .confidence_crises = 0;
        if self.polity(id).cooldowns.contains_key("confidence") {
            return;
        }
        self.confidence_vote(id);
    }
    pub(super) fn confidence_vote(&mut self, id: &CountryId) {
        let odds = self.confidence_odds(id);
        self.set_politics_cooldown(id, "confidence".into(), 365);
        if self.roll(&format!("confidence:{}", id.0), 100) < odds {
            let x = self.own_party_mut(id);
            x.cohesion = (x.cohesion + 8).min(100);
            let c = &mut **self.countries.get_mut(id).expect("country");
            c.legislative_support = (c.legislative_support + 8).min(100);
            self.record_politics(id, true, "The government wins a vote of confidence.".into());
        } else {
            self.call_vote(id, SNAP_DAYS);
            let x = self.own_party_mut(id);
            x.cohesion = (x.cohesion - 8).max(0);
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -6,
                240,
                "Lost the confidence of the house",
            );
            self.record_politics(
                id,
                true,
                format!(
                    "The house brings the government down. The country votes in {SNAP_DAYS} days."
                ),
            );
        }
    }
    /// Bring the deciding vote forward; never past a date already set.
    pub(super) fn call_vote(&mut self, id: &CountryId, days: u32) {
        let day = CampaignDay::new(self.day.units() + days);
        let c = &mut **self.countries.get_mut(id).expect("country");
        if c.next_election.is_some_and(|d| d > day) {
            c.next_election = Some(day);
        }
        self.sync_calendar(id);
    }
    /// Extra sources of authority or doubt that come from the ballot box.
    pub(super) fn electoral_reasons(&self, id: &CountryId) -> Reasons {
        let p = self.polity(id);
        let e = &p.elections;
        let mut t = vec![];
        if p.regime.competitive() {
            t.push((
                "Independent electoral commission".into(),
                (e.commission - 55) / 12,
            ));
            if self.rival_president(id) {
                t.push(("President from a rival camp".into(), -4));
            }
            if p.regime == Regime::Presidential
                && self.house_share(id, &self.countries[id].coalition) < 50
            {
                t.push(("Opposition controls the assembly".into(), -3));
            }
            if e.formation.is_some() {
                t.push(("No government yet".into(), -8));
            }
            if e.dispute.is_some() {
                t.push(("The result is disputed".into(), -10));
            }
            let (held, all) = self.regional_balance(id);
            if held * 3 < all {
                t.push(("Most regions in opposition hands".into(), -2));
            }
            if let Some(x) = self.own_party(id) {
                t.push((
                    "Governing party divided".into(),
                    -(40 - x.cohesion).max(0) / 4,
                ));
            }
        } else {
            let hidden: i32 = p
                .parties
                .iter()
                .filter(|x| x.standing == PartyStanding::Underground)
                .map(|x| x.support)
                .sum();
            t.push(("An underground party".into(), -(hidden / 30).min(5)));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    /// A president and a cabinet from rival camps.
    pub fn rival_president(&self, id: &CountryId) -> bool {
        self.politics_of(id).is_some_and(|p| {
            p.regime == Regime::SemiPresidential
                && p.elections
                    .president
                    .as_ref()
                    .is_some_and(|x| !self.countries[id].coalition.contains(x))
        })
    }
}
