//! A handful of officers: posted under a cover, caught, held, turned, exchanged.
use super::*;

simple_enum!(
    /// What an officer claims to be.
    Cover {
        Diplomat => "Diplomat",
        Business => "Business",
        Academic => "Scholar",
        FalseName => "False name",
    }
);
impl Cover {
    pub fn text(self) -> &'static str {
        match self {
            Self::Diplomat => {
                "Network grows 1 faster. If caught, sent home and rested for half a year"
            }
            Self::Business => "Network grows 1 faster, 2 with a trade agreement. If caught, prison",
            Self::Academic => "You know 6 more about the country. If caught, prison",
            Self::FalseName => {
                "8% less likely to be caught at work. If caught, prison and a louder scandal"
            }
        }
    }
    fn price(self) -> i32 {
        match self {
            Self::Diplomat => 4,
            Self::Business | Self::Academic => 6,
            Self::FalseName => 14,
        }
    }
}
simple_enum!(
    OfficerTrait {
        Charmer => "Charmer",
        Careful => "Careful",
        Daring => "Daring",
        Linguist => "Linguist",
    }
);
impl OfficerTrait {
    pub fn text(self) -> &'static str {
        match self {
            Self::Charmer => "Network grows 1 faster a month",
            Self::Careful => "Operations are 5% less likely to be caught",
            Self::Daring => "Operations are 5% more likely to succeed, and to be caught",
            Self::Linguist => "You know 5 more about the country",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Officer {
    pub id: u64,
    pub owner: CountryId,
    pub name: String,
    /// 1 through 5.
    pub skill: i32,
    pub quality: OfficerTrait,
    pub cover: Cover,
    pub posting: Option<CountryId>,
    /// The government that has this officer in a cell.
    pub held_by: Option<CountryId>,
    pub held_since: Option<CampaignDay>,
    /// Refused to change sides once already.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub refused: bool,
    /// Secretly works for this government. Never shown to the owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turned_by: Option<CountryId>,
    pub rest_until: Option<CampaignDay>,
}
pub const MAX_OFFICERS: usize = 3;
pub const MAX_SKILL: i32 = 5;
/// Opening officers are numbered from here, clear of anything the campaign hands out.
pub(super) const OPENING_OFFICER_ID: u64 = 1 << 40;
pub const OFFICER_REST_DAYS: u32 = 180;
/// Nobody is kept in a cell longer than this.
pub const PRISON_DAYS: u32 = 1080;

impl Officer {
    pub(super) fn opening(owner: &CountryId, index: u64, _start: CampaignDay) -> Self {
        let h = crate::stable_hash(format!("opening-officer:{}:{index}", owner.0).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        Self {
            id: OPENING_OFFICER_ID | ((h >> 30) << 1) | index,
            owner: owner.clone(),
            name: invented_name(&owner.0, &format!("opening-officer:{index}")),
            skill: 2 + (index as i32),
            quality: OfficerTrait::ALL[(mixed >> 40) as usize % OfficerTrait::ALL.len()],
            cover: Cover::Diplomat,
            posting: None,
            held_by: None,
            held_since: None,
            refused: false,
            turned_by: None,
            rest_until: None,
        }
    }
    pub fn free(&self, day: CampaignDay) -> bool {
        self.posting.is_none() && self.held_by.is_none() && self.rest_until.is_none_or(|d| d <= day)
    }
}
impl World {
    fn officer(&self, id: u64) -> Option<&Officer> {
        self.esp().officer(id)
    }
    pub(super) fn officer_mut(&mut self, id: u64) -> Option<&mut Officer> {
        self.esp_mut().officers.iter_mut().find(|o| o.id == id)
    }
    /// Monthly network growth from the officer on the spot.
    pub(in crate::strategy::statecraft) fn officer_growth(
        &self,
        owner: &CountryId,
        target: &CountryId,
    ) -> (String, i32) {
        let Some(o) = self.esp().resident(owner, target) else {
            return (String::new(), 0);
        };
        let cover = match o.cover {
            Cover::Diplomat => 1,
            Cover::Business if self.st().has_pact(owner, target, Pact::Trade) => 2,
            Cover::Business => 1,
            Cover::Academic | Cover::FalseName => 0,
        };
        let charm = i32::from(o.quality == OfficerTrait::Charmer);
        (
            format!("{} on the spot", o.name),
            o.skill / 2 + cover + charm,
        )
    }
    /// The chance that a caught officer changes sides.
    pub fn turning_chance(&self, holder: &CountryId, officer: &Officer) -> i32 {
        (30 + (self.branch_level(holder, ServiceBranch::CounterIntelligence) - 45) / 2
            - 6 * (officer.skill - 2))
            .clamp(5, 60)
    }
    /// How a government holding one of `asker`'s officers answers a request.
    pub fn officer_answer(
        &self,
        asker: &CountryId,
        ours: &Officer,
        theirs: Option<&Officer>,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let Some(holder) = &ours.held_by else {
            return a;
        };
        match theirs {
            Some(t) => {
                a.add("They want their own officer back", 14);
                a.add("How good each officer is", 5 * (t.skill - ours.skill));
            }
            None => {
                a.add("They want to keep the prisoner", -8);
                a.add("Payment and private talks", 10);
                a.add("How good your officer is", -4 * (ours.skill - 2));
            }
        }
        a.add("Opinion", self.st().opinion(asker, holder) / 6);
        a.add("Trust", self.trust(holder, asker) / 8);
        let months =
            ours.held_since
                .map_or(0, |d| self.day.units().saturating_sub(d.units()) / 30) as i32;
        a.add("Time served", (months / 3).min(8));
        a
    }
    pub(super) fn officer_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &IntelligenceOrder,
    ) -> Result<Quote, String> {
        use IntelligenceOrder as I;
        let mut q = Quote::default();
        let own = |id: &u64| {
            self.officer(*id)
                .filter(|o| &o.owner == actor)
                .ok_or("That is not one of your officers.")
        };
        let prisoner = |id: &u64| {
            self.officer(*id)
                .filter(|o| o.held_by.as_ref() == Some(actor))
                .ok_or("You do not hold that officer.")
        };
        match order {
            I::HireOfficer => {
                if self
                    .esp()
                    .officers
                    .iter()
                    .filter(|o| &o.owner == actor)
                    .count()
                    >= MAX_OFFICERS
                {
                    return Err(format!("{MAX_OFFICERS} senior officers at most."));
                }
                q.influence = 15;
                q.lines = vec![
                    "A new senior officer, ready for a posting".into(),
                    "Skill grows with every operation that succeeds".into(),
                ];
            }
            I::PostOfficer {
                officer,
                target,
                cover,
            } => {
                let o = own(officer)?;
                let them = self.other_power(content, actor, target)?;
                if let Some(holder) = &o.held_by {
                    return Err(format!(
                        "{} is in a cell in {}.",
                        o.name,
                        name(content, holder)
                    ));
                }
                if let Some(day) = o.rest_until.filter(|d| *d > self.day) {
                    return Err(format!(
                        "{} is known abroad and rests until {}.",
                        o.name,
                        spelled(day)
                    ));
                }
                if o.posting.as_ref() == Some(target) && o.cover == *cover {
                    return Err(format!("{} is already there.", o.name));
                }
                if self.network(actor, target).is_none() {
                    return Err(format!("Build a network in {them} first."));
                }
                if self
                    .esp()
                    .resident(actor, target)
                    .is_some_and(|x| x.id != o.id)
                {
                    return Err(format!("Another of your officers already works in {them}."));
                }
                if *cover == Cover::Diplomat && self.ties(actor, target) < Ties::Charge {
                    return Err(format!("You have no diplomats in {them} to hide among."));
                }
                q.influence = cover.price();
                q.lines = vec![
                    format!("{} runs your network in {them}", o.name),
                    cover.text().into(),
                    format!(
                        "Skill {}: operations there are {}% more likely to succeed",
                        o.skill,
                        2 * o.skill
                    ),
                    "Costs 0.01 influence a day".into(),
                ];
            }
            I::RecallOfficer { officer } => {
                let o = own(officer)?;
                let Some(place) = &o.posting else {
                    return Err(format!("{} is not posted abroad.", o.name));
                };
                q.lines = vec![format!(
                    "{} comes home from {}",
                    o.name,
                    name(content, place)
                )];
            }
            I::SwapOfficers { ours, theirs } => {
                let o = own(ours)?;
                let t = prisoner(theirs)?;
                if o.held_by.as_ref() != Some(&t.owner) {
                    return Err("Those two are not held by each other's governments.".into());
                }
                let answer = self.officer_answer(actor, o, Some(t));
                if !answer.accepted() {
                    return Err(format!(
                        "{} refuses this exchange.",
                        name(content, &t.owner)
                    ));
                }
                q.influence = 6;
                q.acceptance = Some(answer);
                q.lines = vec![
                    format!(
                        "{} comes home; {} goes back to {}",
                        o.name,
                        t.name,
                        name(content, &t.owner)
                    ),
                    "+3 opinion on both sides".into(),
                ];
            }
            I::BuyBack { officer } => {
                let o = own(officer)?;
                let Some(holder) = &o.held_by else {
                    return Err(format!("{} is not a prisoner.", o.name));
                };
                let answer = self.officer_answer(actor, o, None);
                if !answer.accepted() {
                    return Err(format!(
                        "{} will not let {} go: {} points short.",
                        name(content, holder),
                        o.name,
                        1 - answer.score()
                    ));
                }
                q.influence = 12;
                q.cash = Money(self.bps(content, actor, 2));
                q.acceptance = Some(answer);
                q.lines = vec![format!("{} comes home", o.name)];
            }
            I::TurnOfficer { officer } => {
                let o = prisoner(officer)?;
                if o.refused {
                    return Err(format!("{} has already refused you.", o.name));
                }
                let chance = self.turning_chance(actor, o);
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "{chance}% chance that {} goes home and works for you",
                        o.name
                    ),
                    format!(
                        "Operations of {} against you would then usually fail",
                        name(content, &o.owner)
                    ),
                    "One attempt only".into(),
                ];
            }
            I::ReleaseOfficer { officer } => {
                let o = prisoner(officer)?;
                q.lines = vec![
                    format!("+6 opinion with {}", name(content, &o.owner)),
                    format!("+4 trust from {}", name(content, &o.owner)),
                ];
            }
            _ => return Err("Not an order about officers.".into()),
        }
        Ok(q)
    }
    pub(super) fn apply_officer(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &IntelligenceOrder,
        quote: &Quote,
    ) {
        use IntelligenceOrder as I;
        match order {
            I::HireOfficer => {
                let number = self.st_mut().allocate();
                let key = format!("{}:officer:{number}", self.seed);
                let skill = 1 + self.fixed_draw(&format!("{key}:skill"), 3);
                let quality = OfficerTrait::ALL[self
                    .fixed_draw(&format!("{key}:quality"), OfficerTrait::ALL.len() as i32)
                    as usize];
                let hired = Officer {
                    id: number,
                    owner: id.clone(),
                    name: invented_name(&id.0, &key),
                    skill,
                    quality,
                    cover: Cover::Diplomat,
                    posting: None,
                    held_by: None,
                    held_since: None,
                    refused: false,
                    turned_by: None,
                    rest_until: None,
                };
                self.event(id, false, format!("{} joins the service.", hired.name));
                self.esp_mut().officers.push(hired);
            }
            I::PostOfficer {
                officer,
                target,
                cover,
            } => {
                let them = name(content, target);
                if let Some(o) = self.officer_mut(*officer) {
                    o.posting = Some(target.clone());
                    o.cover = *cover;
                    let text = format!("{} takes over the network in {them}.", o.name);
                    self.event(id, false, text);
                }
            }
            I::RecallOfficer { officer } => {
                if let Some(o) = self.officer_mut(*officer) {
                    o.posting = None;
                    let text = format!("{} comes home.", o.name);
                    self.event(id, false, text);
                }
            }
            I::SwapOfficers { ours, theirs } => {
                let other = self.officer(*theirs).map(|o| o.owner.clone());
                self.free_officer(*ours);
                self.free_officer(*theirs);
                if let Some(other) = other {
                    self.incident(id, &other, "An exchange of prisoners", 3);
                    self.world_news(
                        &[id, &other],
                        &format!(
                            "{} and {} exchange two imprisoned officers on a quiet airfield.",
                            name(content, id),
                            name(content, &other)
                        ),
                    );
                }
            }
            I::BuyBack { officer } => {
                self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "A quiet payment abroad",
                    false,
                );
                self.free_officer(*officer);
                if let Some(o) = self.officer(*officer) {
                    let text = format!("{} is home again.", o.name);
                    self.event(id, false, text);
                }
            }
            I::TurnOfficer { officer } => self.turn_officer(content, id, *officer),
            I::ReleaseOfficer { officer } => {
                if let Some(o) = self.officer(*officer).cloned() {
                    self.free_officer(*officer);
                    self.incident(id, &o.owner, "An imprisoned officer let go", 6);
                    self.shift_trust(&o.owner, id, 4);
                    let me = name(content, id);
                    let own = o.owner == self.player;
                    self.event(&o.owner, own, format!("{me} lets {} go home.", o.name));
                    self.event(id, false, format!("{} is put on a plane home.", o.name));
                }
            }
            _ => {}
        }
    }
    fn turn_officer(&mut self, content: &Content, holder: &CountryId, officer: u64) {
        let Some(o) = self.officer(officer).cloned() else {
            return;
        };
        let works = self.roll(&format!("turn:{officer}"), 100) < self.turning_chance(holder, &o);
        if works {
            self.free_officer(officer);
            if let Some(x) = self.officer_mut(officer) {
                x.turned_by = Some(holder.clone());
            }
            self.event(
                holder,
                false,
                format!("{} agrees to work for you and is sent home.", o.name),
            );
            let me = name(content, holder);
            let own = o.owner == self.player;
            self.event(&o.owner, own, format!("{me} lets {} go home.", o.name));
        } else {
            if let Some(x) = self.officer_mut(officer) {
                x.refused = true;
            }
            self.event(holder, false, format!("{} will not change sides.", o.name));
        }
    }
    /// Out of the cell and home to rest.
    pub(super) fn free_officer(&mut self, id: u64) {
        let rest = self.in_days(OFFICER_REST_DAYS);
        if let Some(o) = self.officer_mut(id) {
            o.held_by = None;
            o.held_since = None;
            o.posting = None;
            o.refused = false;
            o.rest_until = Some(rest);
        }
    }
    /// The officer on the spot is found out: sent home under a diplomat's cover,
    /// arrested under any other.
    pub(in crate::strategy::statecraft) fn officer_exposed(
        &mut self,
        content: &Content,
        owner: &CountryId,
        target: &CountryId,
    ) {
        let Some(o) = self.esp().resident(owner, target).cloned() else {
            return;
        };
        let (me, them) = (name(content, owner), name(content, target));
        let day = self.day;
        let (mine, theirs) = (owner == &self.player, target == &self.player);
        if o.cover == Cover::Diplomat {
            self.free_officer(o.id);
            self.event(owner, mine, format!("{} is expelled from {them}.", o.name));
            self.event(
                target,
                false,
                format!("{} of {me} is put on a plane.", o.name),
            );
        } else {
            if let Some(x) = self.officer_mut(o.id) {
                x.posting = None;
                x.held_by = Some(target.clone());
                x.held_since = Some(day);
            }
            if o.cover == Cover::FalseName {
                self.incident(owner, target, "An officer under a false name", -5);
            }
            self.event(
                owner,
                mine,
                format!(
                    "{} is arrested in {them}. You can ask for an exchange.",
                    o.name
                ),
            );
            self.event(
                target,
                theirs,
                format!(
                    "{} of {me} is in your custody. Turn, exchange or release the officer.",
                    o.name
                ),
            );
        }
    }
}
