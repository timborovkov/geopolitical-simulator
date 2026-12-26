//! Fronts, formations, equipment, supply, occupation and peace settlements.
//!
//! National army, navy and air strength stay authoritative: formations only say how
//! that strength is divided, so recruits, losses and events never need to be copied.
//! Commanders, doctrines, terrain, garrisons, prices and the nuclear ladder are
//! authored game values. Nothing here describes real plans, people or weapons.
mod ai;
mod alarm;
mod apply;
mod axis;
mod battles;
mod campaigns;
mod casus;
mod ceasefire;
mod clauses;
mod forces;
mod fronts;
mod nuclear;
mod occupation;
mod opening_wars;
mod orders;
mod peace;
mod skirmishes;
mod will;

use super::*;
pub use alarm::*;
pub use axis::*;
use battles::*;
pub use campaigns::*;
pub use casus::*;
pub use ceasefire::*;
pub use clauses::*;
pub use forces::*;
pub(super) use forces::{Officers, has_officers};
pub use fronts::*;
pub use nuclear::*;
pub use opening_wars::*;
pub use peace::*;
pub use skirmishes::*;

// ---- Connections to the other systems --------------------------------------
impl World {
    /// The world's judgement of a conquest. Fear of it is counted apart, by onlooker:
    /// see [`World::alarm_spread`].
    pub(crate) fn theatre_infamy(&mut self, id: &CountryId, amount: i32, reason: &str) {
        self.add_infamy(id, amount, reason);
        self.nation_mut(id).gain_prestige(-amount / 4);
        self.shift_tension(amount / 6);
    }
}

/// Labels and lists for the plain enums of this module.
macro_rules! choices {
    ($(#[$m:meta])* $name:ident { $($v:ident => $label:expr),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$v),+];
            pub fn label(self) -> &'static str { match self { $(Self::$v => $label),+ } }
        }
    };
}
choices!(FormationKind {
    Infantry => "Infantry army",
    Armoured => "Armoured army",
    Expeditionary => "Expeditionary corps",
    Special => "Special forces",
    Carrier => "Carrier group",
    Escort => "Surface fleet",
    Submarine => "Submarine fleet",
    Fighter => "Fighter wing",
    Strike => "Strike wing",
});
choices!(CommanderTrait {
    Bold => "Bold",
    Careful => "Careful",
    Planner => "Planner",
    Quartermaster => "Quartermaster",
    Inspiring => "Inspiring",
    Specialist => "Rough-country specialist",
});
choices!(
    /// How hard one side presses on a front.
    FrontOrder {
        FallBack => "Fall back",
        Hold => "Hold",
        Probe => "Probe",
        Push => "Push",
        AllOut => "All-out",
    }
);
choices!(Production {
    Civilian => "Peace economy",
    Standard => "Standard orders",
    Priority => "Defence priority",
    Total => "War economy",
});
choices!(Doctrine {
    Firepower => "Massed Firepower",
    Manoeuvre => "Manoeuvre",
    Depth => "Defence in Depth",
});
choices!(FrontKind { Land => "Land front", Landing => "Landings", Proxy => "Proxy theatre" });
choices!(Terrain {
    Plains => "Plains",
    Mountains => "Mountains",
    Jungle => "Jungle",
    Steppe => "Open steppe",
    Coast => "Defended coast",
    Desert => "Desert",
});
choices!(CampaignPace { Cautious => "Cautious", Steady => "Steady", Storm => "Storm" });
choices!(Garrison { Light => "Light", Standard => "Standard", Heavy => "Heavy" });

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TheatreState {
    pub commands: BTreeMap<CountryId, HighCommand>,
    pub fronts: Vec<Front>,
    /// One record per war, by war ID.
    pub rooms: BTreeMap<u64, WarRoom>,
    pub campaigns: Vec<Campaign>,
    /// Occupied and annexed regional states by code.
    pub holdings: BTreeMap<String, Holding>,
    pub cases: Vec<Case>,
    pub grievances: Vec<Grievance>,
    /// Peace terms and ceasefires waiting for the player.
    pub offers: Vec<Settlement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grounds: Vec<Ground>,
    /// What each running war was declared over, by war ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub causes: BTreeMap<u64, WarCause>,
    /// Onlooker, then the government it fears.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub alarm: BTreeMap<CountryId, BTreeMap<CountryId, Alarm>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guarantees: Vec<Guarantee>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clauses: Vec<Clause>,
    /// Running ceasefires, by war ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ceasefires: BTreeMap<u64, Ceasefire>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frozen: Vec<FrozenConflict>,
    /// Clashes waiting for the player's answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skirmishes: Vec<Skirmish>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clashes: Vec<ClashRecord>,
    /// Where each side of a front is heading, by front ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub axes: BTreeMap<u64, FrontAxis>,
    /// Provinces of the powers in enemy hands.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ground: BTreeMap<String, HeldGround>,
    /// Provinces signed away, and who still wants them back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub claims: BTreeMap<String, ProvinceClaim>,
    /// Wars that were being fought before the campaign, finished ones too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub old_wars: Vec<OldWar>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TheatreOrder {
    /// `None` follows the national stance.
    SetFrontOrder {
        front: u64,
        order: Option<FrontOrder>,
    },
    /// The province an army works towards. `None` leaves it to the staff.
    SetAxis {
        front: u64,
        province: Option<String>,
    },
    /// `None` returns the formation to staff control.
    AssignFormation {
        formation: u32,
        post: Option<u64>,
    },
    Reorganise {
        formation: u32,
        kind: FormationKind,
    },
    ReplaceCommander {
        formation: u32,
    },
    Exercise,
    SetProduction {
        level: Production,
    },
    StudyDoctrine {
        path: Doctrine,
    },
    Blockade {
        war: u64,
        impose: bool,
    },
    /// Prepare a public case against a power or a regional state.
    BuildCase {
        target: String,
    },
    Invade {
        target: String,
    },
    SetCampaignPace {
        campaign: u64,
        pace: CampaignPace,
    },
    Withdraw {
        campaign: u64,
    },
    SetGarrison {
        state: String,
        level: Garrison,
    },
    Integrate {
        state: String,
        on: bool,
    },
    Release {
        state: String,
    },
    MakeProtectorate {
        state: String,
    },
    Annex {
        state: String,
    },
    OfferSettlement {
        war: u64,
        /// What the enemy must accept.
        demands: Vec<Demand>,
        /// What you accept in return.
        concessions: Vec<Demand>,
    },
    AnswerSettlement {
        offer: u64,
        accept: bool,
    },
    /// Refuse the standoff that ends wars between nuclear powers.
    Defy {
        war: u64,
    },
    StandDown {
        war: u64,
    },
    /// Offer a ceasefire, or propose to renew one.
    ProposeCeasefire {
        war: u64,
    },
    /// Open fire while a ceasefire still holds.
    BreakCeasefire {
        war: u64,
    },
    /// Take one junior partner out of a war: yourself, or one of theirs.
    SeparatePeace {
        war: u64,
        with: CountryId,
    },
    /// Stop keeping one term of an old peace.
    BreakClause {
        clause: u64,
    },
    /// Turn an armistice into a peace.
    SignPeace {
        with: CountryId,
    },
    AnswerClash {
        clash: u64,
        answer: ClashAnswer,
    },
    /// One limited blow without a declaration of war.
    Strike {
        target: CountryId,
        kind: ClashKind,
    },
    GuaranteeState {
        state: String,
    },
}

impl TheatreState {
    pub(super) fn opening(content: &Content) -> Self {
        let commands = content
            .strategy
            .iter()
            .flat_map(|rules| &rules.nations)
            .map(|p| (p.country.clone(), HighCommand::opening(p)))
            .collect();
        Self {
            commands,
            ..Self::default()
        }
    }
    pub fn front(&self, id: u64) -> Option<&Front> {
        self.fronts.iter().find(|f| f.id == id)
    }
    pub fn fronts_of(&self, war: u64) -> impl Iterator<Item = &Front> {
        self.fronts.iter().filter(move |f| f.war == war)
    }
    pub fn campaign(&self, id: u64) -> Option<&Campaign> {
        self.campaigns.iter().find(|c| c.id == id)
    }
    pub fn command(&self, id: &CountryId) -> Option<&HighCommand> {
        self.commands.get(id)
    }
    /// Regional states held by one power.
    pub fn held_by<'a>(
        &'a self,
        id: &'a CountryId,
    ) -> impl Iterator<Item = (&'a String, &'a Holding)> {
        self.holdings.iter().filter(move |(_, h)| &h.owner == id)
    }
}
impl World {
    pub(crate) fn th(&self) -> &TheatreState {
        &self.st().theatre
    }
    pub(crate) fn th_mut(&mut self) -> &mut TheatreState {
        &mut self.st_mut().theatre
    }
    /// Government that occupies or has annexed a regional state, and whether it is annexed.
    pub fn holder_of(&self, code: &str) -> Option<(CountryId, bool)> {
        let holding = self.strategy.as_ref()?.theatre.holdings.get(code)?;
        Some((holding.owner.clone(), holding.annexed))
    }
    /// Every day, after agendas, recruits and wars have moved.
    pub(super) fn theatre_daily(&mut self, content: &Content, ids: &[CountryId]) {
        self.study_and_refit(content, ids);
        self.step_campaigns(content);
        self.keep_holdings();
        self.settle_ground(content);
        let day = self.day;
        let lapsed: Vec<u64> = self
            .th()
            .offers
            .iter()
            .filter(|o| o.expires <= day || self.st().war(o.war).is_none())
            .map(|o| o.id)
            .collect();
        let state = self.th_mut();
        state.offers.retain(|o| !lapsed.contains(&o.id));
        state.grievances.retain(|g| g.until > day);
        state.cases.retain(|c| c.expires > day);
        state.grounds.retain(|g| g.until > day);
        self.lapse_skirmishes(content);
        if day.units() % 30 == 20 {
            self.step_skirmishes(content, ids);
        }
        if day.units().is_multiple_of(7) {
            self.refill_stores(ids);
        }
    }
    /// Every thirtieth day, after the strategic cash settlement.
    pub(super) fn theatre_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let fighting = self.st().wars_of(id).next().is_some();
            let command = self.command_mut(id);
            if !fighting {
                command.weariness = (command.weariness - 1).max(0);
            }
        }
        self.settle_holdings(content);
        self.ground_monthly(content, ids);
        self.unmask_forgeries(content);
        self.settle_clauses(content);
        self.settle_frozen(content);
        self.settle_alarm(content, ids);
        for id in ids {
            self.territory_accounts(content, id);
        }
        // The month's drift of influence passes held states by.
        self.keep_holdings();
    }
    /// Once a month for each government the player does not control.
    pub(super) fn theatre_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_theatre_turn(content, id);
    }
    pub(crate) fn command_of(&self, id: &CountryId) -> &HighCommand {
        &self.th().commands[id]
    }
    pub(crate) fn command_mut(&mut self, id: &CountryId) -> &mut HighCommand {
        self.th_mut().commands.get_mut(id).expect("high command")
    }
    pub(super) fn theatre_validate(&self, content: &Content) -> Result<(), String> {
        let (state, rules) = (self.st(), content.strategy.as_ref().expect("rules"));
        let theatre = &state.theatre;
        let fail = |what: &str| Err(format!("Invalid theatre state: {what}"));
        let percent = |v: i32| (0..=100).contains(&v);
        let known = |id: &CountryId| state.nations.contains_key(id);
        if theatre.commands.len() != state.nations.len()
            || theatre.commands.iter().any(|(id, c)| {
                let mut seen = std::collections::BTreeSet::new();
                !known(id)
                    || !(3..=8).contains(&c.formations.len())
                    || !percent(c.equipment)
                    || !percent(c.fuel)
                    || !percent(c.weariness)
                    || !(0..=4).contains(&c.steps)
                    || c.doctrine.is_none() && c.steps != 0
                    || c.formations.iter().any(|f| {
                        !seen.insert(f.id)
                            || !percent(f.organisation)
                            || !percent(f.commander.experience)
                            || !(1..=100).contains(&f.weight)
                            || f.pinned && f.post.is_none()
                    })
            })
        {
            return fail("high commands");
        }
        let mut fronts = std::collections::BTreeSet::new();
        if theatre.fronts.iter().any(|f| {
            f.id >= state.next_id
                || !fronts.insert(f.id)
                || !(-100..=100).contains(&f.progress)
                || f.planning.iter().any(|p| !(0..=60).contains(p))
                || !known(&f.sides[0])
                || !known(&f.sides[1])
        }) || theatre.rooms.values().any(|r| {
            !(0..=NUCLEAR_TOP).contains(&r.ladder) || !(-100..=100).contains(&r.sea_control)
        }) {
            return fail("fronts");
        }
        if !self.axis_valid() {
            return fail("occupied provinces");
        }
        if theatre.campaigns.iter().any(|c| {
            c.id >= state.next_id
                || !known(&c.actor)
                || rules.minor(&c.target).is_none()
                || !(-100..=100).contains(&c.progress)
        }) || theatre.holdings.iter().any(|(code, h)| {
            rules.minor(code).is_none()
                || !known(&h.owner)
                || !percent(h.resistance)
                || !percent(h.integration)
        }) {
            return fail("campaigns and occupations");
        }
        let target = |t: &String| known(&CountryId(t.clone())) || rules.minor(t).is_some();
        if theatre
            .cases
            .iter()
            .any(|c| !known(&c.actor) || !target(&c.target))
            || theatre
                .grievances
                .iter()
                .any(|g| !known(&g.holder) || !known(&g.against))
            || theatre.offers.iter().any(|o| o.id >= state.next_id)
        {
            return fail("cases and offers");
        }
        if !self.grounds_valid(content) {
            return fail("grounds for war");
        }
        if !self.alarm_valid(content) {
            return fail("alarm and guarantees");
        }
        if !self.clauses_valid(content) || !self.ceasefires_valid() {
            return fail("peace terms and ceasefires");
        }
        if !self.skirmishes_valid(content) {
            return fail("clashes");
        }
        Ok(())
    }
}
