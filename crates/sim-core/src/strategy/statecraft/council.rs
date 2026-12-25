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
pub(super) const LOBBY: i32 = 12;
/// Smallest leaning that becomes a yes or a no.
const DECIDED: i32 = 6;
const VETO_AT: i32 = -26;

simple_enum!(Ballot { Yes => "For", No => "Against", Abstain => "Abstain" });

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    Condemn {
        target: CountryId,
    },
    Sanctions {
        target: CountryId,
    },
    Ceasefire {
        war: u64,
    },
    Peacekeepers {
        state: String,
    },
    AidProgramme {
        region: String,
    },
    ArmsLimits,
    ClimateCompact,
    TradeRound,
    Recognition {
        state: String,
    },
    /// Admit nuclear inspectors, or be known for refusing.
    NuclearInspection {
        target: CountryId,
    },
    /// Call every government to sign the test ban.
    TestBanAppeal,
    /// The nuclear powers agree on cuts they all make together.
    DisarmamentConference,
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
            Self::NuclearInspection { .. } => "Nuclear inspection",
            Self::TestBanAppeal => "Test ban appeal",
            Self::DisarmamentConference => "Disarmament conference",
        }
    }
    /// Binding resolutions can be vetoed; programmes of the whole assembly cannot.
    pub fn binding(&self) -> bool {
        !matches!(
            self,
            Self::AidProgramme { .. }
                | Self::ArmsLimits
                | Self::ClimateCompact
                | Self::TradeRound
                | Self::TestBanAppeal
                | Self::DisarmamentConference
        )
    }
    pub fn target(&self) -> Option<&CountryId> {
        match self {
            Self::Condemn { target }
            | Self::Sanctions { target }
            | Self::NuclearInspection { target } => Some(target),
            _ => None,
        }
    }
    pub(super) fn days(&self) -> u32 {
        match self {
            Self::Condemn { .. } | Self::Peacekeepers { .. } => 360,
            Self::Ceasefire { .. } | Self::Recognition { .. } => 30,
            Self::ArmsLimits | Self::TradeRound | Self::DisarmamentConference => 1080,
            Self::NuclearInspection { .. } | Self::TestBanAppeal => 720,
            Self::Sanctions { .. } | Self::AidProgramme { .. } | Self::ClimateCompact => 720,
        }
    }
}
pub fn motion_text(content: &Content, motion: &Motion) -> String {
    match motion {
        Motion::Condemn { target } => format!("Condemn {}", name(content, target)),
        Motion::Sanctions { target } => format!("Sanctions on {}", name(content, target)),
        Motion::NuclearInspection { target } => {
            format!("Nuclear inspectors for {}", name(content, target))
        }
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

/// Regions whose governments mostly give development aid. Authored from the year 2000.
pub(super) fn aid_donor_region(region: &str) -> bool {
    ["europe", "north_america", "east_asia"].contains(&region)
}
impl World {
    pub(in crate::strategy) fn council_condemns(&self, id: &CountryId) -> bool {
        self.sc()
            .resolutions
            .iter()
            .any(|r| r.motion.target() == Some(id))
    }
    /// Share of a region's weight held in one power's sphere, in percent.
    pub(super) fn region_hold(&self, content: &Content, region: &str, id: &CountryId) -> i32 {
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
        // Members of a union with one foreign policy speak with one voice.
        let voice = self.speaks_for(id);
        if &voice != id {
            let score = self.power_stance(content, motion, sponsor, &voice).score();
            let mut a = Acceptance::default();
            a.add(format!("Votes with {}", name(content, &voice)), score);
            return a;
        }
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
                    if self.sc().share_org(id, target) {
                        a.add(format!("Partner of {tn}"), -15);
                    }
                    if self.sc().is_rival(id, target) {
                        a.add(format!("Rival of {tn}"), 12);
                    }
                    if heavy {
                        a.add(
                            "Their nuclear offences",
                            self.nuclear_council_weight(target),
                        );
                    }
                    if heavy && state.has_pact(id, target, Pact::Trade) {
                        a.add("Trade they would lose", -10);
                    }
                    if !open {
                        a.add("Concern about a precedent", -8);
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
            Motion::NuclearInspection { .. }
            | Motion::TestBanAppeal
            | Motion::DisarmamentConference => {
                self.nuclear_motion_stance(content, id, motion, &mut a)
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
                a.add("Its reasons for war", -self.war_excuse(target));
                a.add("Reluctance to judge", if heavy { -20 } else { -11 });
                if heavy {
                    a.add(
                        "Their nuclear offences",
                        self.nuclear_council_weight(target),
                    );
                }
            }
            Motion::NuclearInspection { target } => {
                a.add("Suspicion of a secret programme", 14);
                a.add(
                    format!("Ties to {}", name(content, target)),
                    -self.region_hold(content, region, target),
                );
            }
            Motion::TestBanAppeal | Motion::DisarmamentConference => {
                a.add("Those without the weapons want fewer of them", 24);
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
                } else if aid_donor_region(region) {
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
        // Countries built from the tables sit in their regional group; only one that the
        // player leads speaks for itself.
        let powers = (self.countries.keys())
            .filter(|c| !is_world_power(&c.0) || **c == self.player)
            .map(|c| {
                let votes = if is_world_power(&c.0) { 1 } else { POWER_VOTES };
                (c.0.clone(), votes)
            });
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
    pub(super) fn motion_legal(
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
                if matches!(motion, Motion::Sanctions { .. })
                    && self.infamy(target) < WARY_AT
                    && !self.nuclear_council_case(target)
                {
                    return Err(format!(
                        "Nobody will debate sanctions while {them} has less than {WARY_AT} infamy."
                    ));
                }
            }
            Motion::Ceasefire { war } => {
                state.war(*war).ok_or("That war is over.")?;
                self.guns_silent(*war)?;
                let since = |v: &VoteRecord| self.day.units() - v.day.units();
                if (self.sc().votes.iter()).any(|v| &v.motion == motion && since(v) < 270) {
                    return Err("The council voted on this war within the last nine months.".into());
                }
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
                if aid_donor_region(region) {
                    return Err(format!(
                        "{} pays for aid programmes. Choose a poorer region.",
                        region_name(content, region)
                    ));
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
            Motion::NuclearInspection { .. }
            | Motion::TestBanAppeal
            | Motion::DisarmamentConference => self.nuclear_motion_legal(content, actor, motion)?,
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
            Motion::NuclearInspection { .. }
            | Motion::TestBanAppeal
            | Motion::DisarmamentConference => self.nuclear_motion_effects(content, motion),
            Motion::Ceasefire { .. } => vec![
                format!(
                    "Fighting stops for {CEASEFIRE_DAYS} days if both leaders agree and neither is close to victory"
                ),
                "A leader who fights on gains 5 infamy, or 12 when close to victory".into(),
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
}
