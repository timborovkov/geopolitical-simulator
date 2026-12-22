//! The world council: motions, delegations, lobbying, vetoes and resolutions.
use super::super::views::{name, target_name};
use super::*;

/// Governments whose "no" blocks a binding resolution.
pub const PERMANENT_MEMBERS: [&str; 5] = ["CHN", "FRA", "GBR", "RUS", "USA"];
pub const SESSION_DAYS: u32 = 90;
/// Day of each session on which delegates vote.
const VOTE_AT: u32 = 74;
/// A motion needs this long on the table before a vote.
const NOTICE_DAYS: u32 = 10;
pub const DOCKET_SIZE: usize = 4;
/// Votes cast by each power's delegation.
pub const POWER_VOTES: i32 = 3;
const LOBBY: i32 = 12;
/// Smallest leaning that becomes a yes or a no.
const DECIDED: i32 = 6;
const VETO_AT: i32 = -26;

simple_enum!(Ballot { Yes => "For", No => "Against", Abstain => "Abstain" });

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    Condemn { target: CountryId },
    Sanctions { target: CountryId },
    Ceasefire { war: u64 },
    Peacekeepers { state: String },
    AidProgramme { region: String },
    ArmsLimits,
    ClimateCompact,
    TradeRound,
    Recognition { state: String },
}
impl Motion {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Condemn { .. } => "Condemnation",
            Self::Sanctions { .. } => "Sanctions regime",
            Self::Ceasefire { .. } => "Ceasefire",
            Self::Peacekeepers { .. } => "Peacekeeping mission",
            Self::AidProgramme { .. } => "Aid programme",
            Self::ArmsLimits => "Arms limits",
            Self::ClimateCompact => "Climate compact",
            Self::TradeRound => "World trade round",
            Self::Recognition { .. } => "Recognition",
        }
    }
    /// Binding resolutions can be vetoed; programmes of the whole assembly cannot.
    pub fn binding(&self) -> bool {
        !matches!(
            self,
            Self::AidProgramme { .. } | Self::ArmsLimits | Self::ClimateCompact | Self::TradeRound
        )
    }
    pub fn target(&self) -> Option<&CountryId> {
        match self {
            Self::Condemn { target } | Self::Sanctions { target } => Some(target),
            _ => None,
        }
    }
    fn days(&self) -> u32 {
        match self {
            Self::Condemn { .. } | Self::Peacekeepers { .. } => 360,
            Self::Ceasefire { .. } | Self::Recognition { .. } => 30,
            Self::ArmsLimits | Self::TradeRound => 1080,
            Self::Sanctions { .. } | Self::AidProgramme { .. } | Self::ClimateCompact => 720,
        }
    }
}
pub fn motion_text(content: &Content, motion: &Motion) -> String {
    match motion {
        Motion::Condemn { target } => format!("Condemn {}", name(content, target)),
        Motion::Sanctions { target } => format!("Sanctions on {}", name(content, target)),
        Motion::Ceasefire { .. } => "Demand a ceasefire".into(),
        Motion::Peacekeepers { state } => {
            format!("Peacekeepers for {}", target_name(content, state))
        }
        Motion::AidProgramme { region } => format!("Aid for {}", region_name(content, region)),
        Motion::Recognition { state } => {
            format!("Recognise the order in {}", target_name(content, state))
        }
        other => other.label().into(),
    }
}
pub fn region_name(content: &Content, region: &str) -> String {
    content
        .strategy
        .as_ref()
        .and_then(|s| s.regions.get(region).cloned())
        .unwrap_or_else(|| region.into())
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CouncilMotion {
    pub id: u64,
    pub motion: Motion,
    /// Absent when the council's own secretariat put it on the agenda.
    pub sponsor: Option<CountryId>,
    pub tabled: CampaignDay,
    pub vote_on: CampaignDay,
    /// Voter (power or region) to accumulated persuasion.
    pub pressure: BTreeMap<String, i32>,
    /// Who has already lobbied whom.
    pub lobbied: Vec<(CountryId, String)>,
    /// Instructions already given to a delegation.
    pub ballots: BTreeMap<CountryId, Ballot>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Resolution {
    pub motion: Motion,
    pub sponsor: Option<CountryId>,
    pub passed: CampaignDay,
    pub until: CampaignDay,
    /// Powers that voted for it and carry it out.
    pub supporters: Vec<CountryId>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VoteRecord {
    pub motion: Motion,
    pub sponsor: Option<CountryId>,
    pub day: CampaignDay,
    pub ballots: BTreeMap<String, Ballot>,
    pub yes: i32,
    pub no: i32,
    pub abstain: i32,
    pub vetoes: Vec<CountryId>,
    pub passed: bool,
}
/// One delegation in a projected vote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delegation {
    /// Country or region code.
    pub voter: String,
    pub votes: i32,
    pub ballot: Ballot,
    pub veto: bool,
    pub reasons: Acceptance,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoteProjection {
    pub delegations: Vec<Delegation>,
    pub yes: i32,
    pub no: i32,
    pub abstain: i32,
    pub vetoes: Vec<CountryId>,
    pub passes: bool,
}

/// The next day on which the council votes on a motion tabled today.
pub fn next_vote(day: CampaignDay) -> CampaignDay {
    let d = day.units() + NOTICE_DAYS;
    let base = d / SESSION_DAYS * SESSION_DAYS + VOTE_AT;
    CampaignDay::new(if base >= d { base } else { base + SESSION_DAYS })
}
/// Votes a regional group of smaller states casts together.
pub fn region_votes(content: &Content, region: &str) -> i32 {
    let states = content.strategy.as_ref().map_or(0, |s| {
        s.minors.iter().filter(|m| m.region == region).count() as i32
    });
    (states + 3) / 4
}

impl World {
    pub(super) fn council_condemns(&self, id: &CountryId) -> bool {
        self.sc()
            .resolutions
            .iter()
            .any(|r| r.motion.target() == Some(id))
    }
    /// Share of a region's weight held in one power's sphere, in percent.
    fn region_hold(&self, content: &Content, region: &str, id: &CountryId) -> i32 {
        let (mut held, mut total) = (0, 0);
        for m in content
            .strategy
            .iter()
            .flat_map(|s| &s.minors)
            .filter(|m| m.region == region)
        {
            total += m.weight * 100;
            held += m.weight * self.share_in(id, &m.code);
        }
        held * 100 / total.max(1)
    }
    /// Why a delegation leans for (positive) or against a motion.
    pub fn council_stance(
        &self,
        content: &Content,
        motion: &Motion,
        sponsor: Option<&CountryId>,
        voter: &str,
    ) -> Acceptance {
        let power = CountryId(voter.into());
        if self.countries.contains_key(&power) {
            self.power_stance(content, motion, sponsor, &power)
        } else {
            self.region_stance(content, motion, sponsor, voter)
        }
    }
    fn power_stance(
        &self,
        content: &Content,
        motion: &Motion,
        sponsor: Option<&CountryId>,
        id: &CountryId,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        let temper = self.temper(content, id);
        let open = self.is_competitive(content, id);
        if let Some(s) = sponsor {
            if s == id {
                a.add("Their own motion", 60);
            } else {
                let sn = name(content, s);
                a.add(format!("Opinion of {sn}"), state.opinion(id, s) / 5);
                if self
                    .sc()
                    .treaties_between(id, s)
                    .any(|t| t.gives(id).contains(&TreatyArticle::CouncilSupport))
                {
                    a.add(format!("Promised its vote to {sn}"), 25);
                }
            }
        }
        match motion {
            Motion::Condemn { target } | Motion::Sanctions { target } => {
                let heavy = matches!(motion, Motion::Sanctions { .. });
                let tn = name(content, target);
                if target == id {
                    a.add("It is aimed at them", -100);
                } else {
                    a.add(format!("Opinion of {tn}"), -state.opinion(id, target) / 2);
                    a.add(format!("Infamy of {tn}"), self.infamy(target) / 2);
                    if state.has_pact(id, target, Pact::Alliance) {
                        a.add(format!("Allied to {tn}"), -45);
                    }
                    if self.sc().share_bloc(id, target) {
                        a.add(format!("In a bloc with {tn}"), -15);
                    }
                    if self.sc().is_rival(id, target) {
                        a.add(format!("Rival of {tn}"), 12);
                    }
                    if heavy && state.has_pact(id, target, Pact::Trade) {
                        a.add("Trade they would lose", -10);
                    }
                    if !open {
                        a.add("No appetite for precedents", -8);
                    }
                }
                a.add("The weight of the measure", if heavy { -22 } else { -10 });
            }
            Motion::Ceasefire { war } => {
                a.add("Peace is popular", 14);
                if let Some(w) = state.war(*war) {
                    if w.side(id).is_some() {
                        a.add(
                            "How their war is going",
                            -w.score_for(id).clamp(-60, 60) - 8,
                        );
                    } else {
                        a.add(
                            "Friendship with the side that gains",
                            if w.score >= 0 {
                                (state.opinion(id, &w.defender) - state.opinion(id, &w.attacker))
                                    / 4
                            } else {
                                (state.opinion(id, &w.attacker) - state.opinion(id, &w.defender))
                                    / 4
                            },
                        );
                    }
                }
            }
            Motion::Peacekeepers { state: code } => {
                a.add("A state in need of calm", 12);
                if let Some(owner) = &state.minors[code].sphere {
                    if owner == id {
                        a.add(
                            "Their own sphere",
                            if sponsor == Some(id) { 10 } else { -28 },
                        );
                    } else {
                        a.add(
                            format!("Opinion of {}", name(content, owner)),
                            -state.opinion(id, owner) / 6,
                        );
                    }
                }
                if !open {
                    a.add("Sovereignty first", -7);
                }
            }
            Motion::AidProgramme { region } => {
                a.add("A good cause", 12);
                a.add("The bill", -10);
                a.add(
                    "Interests in the region",
                    (self.region_hold(content, region, id) / 3).min(15),
                );
            }
            Motion::ArmsLimits => {
                a.add("Lower tension", 4 + state.tension / 5);
                a.add("Attachment to their own arms", -temper * 2 / 3);
                if self.is_nuclear(content, id) {
                    a.add("An arsenal to protect", -6);
                } else {
                    a.add("Smaller forces gain most", 8);
                }
            }
            Motion::ClimateCompact => {
                a.add("Pressure from home", if open { 14 } else { 2 });
                if ["SAU", "RUS", "IRN"].contains(&id.0.as_str()) {
                    a.add("Living off energy exports", -30);
                } else {
                    a.add("Cost to industry", -5);
                }
                if state.nations[id].prestige >= 60 && open && temper >= 40 {
                    a.add("Dislike of being bound", -12);
                }
            }
            Motion::TradeRound => {
                let partners = state.partners(id, Pact::Trade).len() as i32;
                a.add("Appetite for trade", 3 + 3 * partners.min(6));
                if !open {
                    a.add("Protected state industries", -8);
                }
                if temper >= 45 && partners <= 1 {
                    a.add("Distrust of open markets", -10);
                }
            }
            Motion::Recognition { state: code } => {
                a.add("Borders and spheres are awkward", -12);
                if let Some(s) = sponsor.filter(|s| *s != id) {
                    a.add("Friendship with the sponsor", state.opinion(id, s) / 4);
                    let own = self.share_in(id, code);
                    a.add("Their own stake there", -own);
                }
            }
        }
        a.add(
            "Mood of the delegation",
            self.fixed_draw(
                &format!(
                    "mood:{}:{motion:?}:{}",
                    id.0,
                    self.day.units() / SESSION_DAYS
                ),
                9,
            ) - 4,
        );
        a
    }
    fn region_stance(
        &self,
        content: &Content,
        motion: &Motion,
        sponsor: Option<&CountryId>,
        region: &str,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let state = self.st();
        let inside = |code: &str| {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.minor(code))
                .is_some_and(|m| m.region == region)
        };
        if let Some(s) = sponsor {
            let sn = name(content, s);
            a.add(
                format!("Ties to {sn}"),
                self.region_hold(content, region, s) * 2 / 3,
            );
            a.add(
                format!("Standing of {sn}"),
                (state.nations[s].prestige - 40) / 8,
            );
            a.add(format!("Infamy of {sn}"), -self.infamy(s) / 5);
        }
        match motion {
            Motion::Condemn { target } | Motion::Sanctions { target } => {
                let heavy = matches!(motion, Motion::Sanctions { .. });
                let tn = name(content, target);
                a.add(format!("Infamy of {tn}"), self.infamy(target) * 3 / 5);
                a.add(
                    format!("Ties to {tn}"),
                    -self.region_hold(content, region, target),
                );
                a.add("Reluctance to judge", if heavy { -20 } else { -11 });
            }
            Motion::Ceasefire { .. } => a.add("Peace is popular", 26),
            Motion::Peacekeepers { state: code } => {
                a.add(
                    "A state in need of calm",
                    if inside(code) { 24 } else { 11 },
                );
            }
            Motion::AidProgramme { region: r } => {
                if r == region {
                    a.add("The money is for them", 45);
                } else if ["europe", "north_america", "east_asia"].contains(&region) {
                    a.add("A good cause", 8);
                } else {
                    a.add("They would like the same", -4);
                }
            }
            Motion::ArmsLimits => a.add("Small states gain from restraint", 16),
            Motion::ClimateCompact => match region {
                "oceania" | "caribbean" => a.add("Rising seas", 36),
                "middle_east" | "eurasia" => a.add("Living off energy exports", -24),
                "europe" => a.add("Pressure from home", 18),
                _ => a.add("A shared problem", 6),
            },
            Motion::TradeRound => match region {
                "africa" | "south_asia" => a.add("Fear of cheap imports", -9),
                "europe" | "east_asia" | "southeast_asia" => a.add("Living off trade", 18),
                _ => a.add("Hope of new markets", 7),
            },
            Motion::Recognition { state: code } => {
                a.add("Borders and spheres are awkward", -14);
                if inside(code) {
                    a.add("Quiet at last in their own region", 10);
                }
            }
        }
        a.add(
            "Mood of the delegation",
            self.fixed_draw(
                &format!(
                    "mood:{region}:{motion:?}:{}",
                    self.day.units() / SESSION_DAYS
                ),
                9,
            ) - 4,
        );
        a
    }
    /// Everyone who votes: the powers, then the regional groups.
    pub fn council_voters(&self, content: &Content) -> Vec<(String, i32)> {
        let powers = self.countries.keys().map(|c| (c.0.clone(), POWER_VOTES));
        let regions = content
            .strategy
            .iter()
            .flat_map(|s| s.regions.keys())
            .map(|r| (r.clone(), region_votes(content, r)));
        powers.chain(regions).filter(|(_, v)| *v > 0).collect()
    }
    /// The count as it would fall today.
    pub fn council_projection(&self, content: &Content, m: &CouncilMotion) -> VoteProjection {
        let mut p = VoteProjection {
            delegations: vec![],
            yes: 0,
            no: 0,
            abstain: 0,
            vetoes: vec![],
            passes: false,
        };
        for (voter, votes) in self.council_voters(content) {
            let mut reasons = self.council_stance(content, &m.motion, m.sponsor.as_ref(), &voter);
            reasons.add(
                "Persuasion so far",
                m.pressure.get(&voter).copied().unwrap_or(0),
            );
            let id = CountryId(voter.clone());
            let score = reasons.score();
            let permanent = PERMANENT_MEMBERS.contains(&voter.as_str()) && m.motion.binding();
            let ballot = if let Some(b) = m.ballots.get(&id) {
                *b
            } else if id == self.player {
                // The player's delegation waits for instructions.
                if m.sponsor.as_ref() == Some(&id) {
                    Ballot::Yes
                } else {
                    Ballot::Abstain
                }
            } else if score >= DECIDED {
                Ballot::Yes
            } else if permanent && score > VETO_AT {
                // A permanent member that merely dislikes a text lets it pass.
                Ballot::Abstain
            } else if score <= -DECIDED {
                Ballot::No
            } else {
                Ballot::Abstain
            };
            let veto = permanent && ballot == Ballot::No;
            match ballot {
                Ballot::Yes => p.yes += votes,
                Ballot::No => p.no += votes,
                Ballot::Abstain => p.abstain += votes,
            }
            if veto {
                p.vetoes.push(id);
            }
            p.delegations.push(Delegation {
                voter,
                votes,
                ballot,
                veto,
                reasons,
            });
        }
        p.passes = p.yes > p.no && p.vetoes.is_empty();
        p
    }
    fn motion_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        motion: &Motion,
    ) -> Result<(), String> {
        let state = self.st();
        let s = self.sc();
        if s.resolutions.iter().any(|r| &r.motion == motion) {
            return Err("The council has already passed this; it is still in force.".into());
        }
        if s.docket.iter().any(|m| &m.motion == motion) {
            return Err("This is already on the agenda.".into());
        }
        if s.votes
            .iter()
            .any(|v| &v.motion == motion && v.day.units() + 360 > self.day.units())
        {
            return Err("The council voted on this within the last year.".into());
        }
        match motion {
            Motion::Condemn { target } | Motion::Sanctions { target } => {
                let them = self.other_power(content, actor, target)?;
                if state.has_pact(actor, target, Pact::Alliance) {
                    return Err(format!("{them} is your ally."));
                }
                if matches!(motion, Motion::Sanctions { .. }) && self.infamy(target) < WARY_AT {
                    return Err(format!(
                        "Nobody will debate sanctions while {them} has less than {WARY_AT} infamy."
                    ));
                }
            }
            Motion::Ceasefire { war } => {
                state.war(*war).ok_or("That war is over.")?;
            }
            Motion::Peacekeepers { state: code } => {
                let m = state.minors.get(code).ok_or("Unknown regional state.")?;
                if m.stability >= 60 {
                    return Err(format!(
                        "{} is calm; a mission needs stability below 60.",
                        target_name(content, code)
                    ));
                }
            }
            Motion::AidProgramme { region } => {
                if content
                    .strategy
                    .as_ref()
                    .is_none_or(|r| !r.regions.contains_key(region))
                {
                    return Err("Unknown region.".into());
                }
                let running = s
                    .resolutions
                    .iter()
                    .filter(|r| matches!(r.motion, Motion::AidProgramme { .. }))
                    .count();
                if running >= 2 {
                    return Err(
                        "The council already pays for two aid programmes. Wait for one to end."
                            .into(),
                    );
                }
            }
            Motion::Recognition { state: code } => {
                let m = state.minors.get(code).ok_or("Unknown regional state.")?;
                if m.sphere.as_ref() != Some(actor) {
                    return Err(format!(
                        "{} is not in your sphere.",
                        target_name(content, code)
                    ));
                }
            }
            Motion::ArmsLimits | Motion::ClimateCompact | Motion::TradeRound => {}
        }
        Ok(())
    }
    /// Plain effects of a motion that passes.
    pub fn motion_effects(&self, content: &Content, motion: &Motion) -> Vec<String> {
        match motion {
            Motion::Condemn { target } => {
                let them = name(content, target);
                vec![
                    format!("{them}: −6 prestige, +6 infamy"),
                    format!("For a year {them} finds less support in crises"),
                ]
            }
            Motion::Sanctions { target } => vec![
                format!(
                    "{} loses 0.35% of GDP a year for two years",
                    name(content, target)
                ),
                "Governments voting for it lose 0.02% a year enforcing it".into(),
            ],
            Motion::Ceasefire { .. } => vec![
                "The war ends in a white peace unless one side is close to victory".into(),
                "A leader who fights on gains 12 infamy".into(),
            ],
            Motion::Peacekeepers { state } => vec![
                format!("+20 stability in {}", target_name(content, state)),
                "Interventions there are far less likely to succeed".into(),
            ],
            Motion::AidProgramme { region } => vec![
                format!("+6 stability across {}", region_name(content, region)),
                "The sponsor gains 3% influence in its unaligned states".into(),
                "Governments voting for it pay 0.02% of GDP a year for two years".into(),
            ],
            Motion::ArmsLimits => vec![
                "−8 world tension".into(),
                "Expansion costs supporters 15% more for three years".into(),
                "Opponents gain 3 infamy".into(),
            ],
            Motion::ClimateCompact => vec![
                "Supporters pay 0.03% of GDP a year and gain 1 lasting approval".into(),
                "+2 prestige for supporters".into(),
            ],
            Motion::TradeRound => {
                vec!["Supporters gain 0.07% of GDP a year for three years".into()]
            }
            Motion::Recognition { state } => vec![
                format!("+15% influence in {}", target_name(content, state)),
                "−4 infamy for the sponsor".into(),
            ],
        }
    }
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
                        date(vote_on)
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
                    date(vote_on),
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
    fn hold_vote(&mut self, content: &Content, m: &CouncilMotion) {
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
    fn enact_motion(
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
                if w.score.abs() < 60 {
                    self.conclude_war(content, *war, None, "Council ceasefire");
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
