//! Every nuclear decision a government can take, with its price and its reasons.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NuclearOrder {
    // The triad.
    Work {
        kind: NuclearWorkKind,
    },
    Retire {
        leg: NuclearLeg,
    },
    // Policy.
    SetPurpose {
        purpose: NuclearPurpose,
    },
    SetBudget {
        budget: NuclearBudget,
    },
    SetOpenness {
        openness: NuclearOpenness,
    },
    SetExports {
        exports: NuclearExports,
    },
    Protect {
        ally: CountryId,
        covered: bool,
    },
    /// Station weapons with an ally or bring them home.
    Host {
        place: String,
        stationed: bool,
    },
    /// Send another country's weapons home.
    ExpelWeapons {
        owner: CountryId,
    },
    // Doctrine and authority.
    SetDoctrine {
        declared: NuclearDoctrine,
        real: NuclearDoctrine,
    },
    SetAim {
        aim: NuclearAim,
    },
    SetAuthority {
        authority: LaunchAuthority,
    },
    Delegate {
        on: bool,
    },
    SetAlert {
        alert: NuclearAlert,
    },
    // Programme.
    StartProgramme {
        open: bool,
        cover: bool,
    },
    SetEffort {
        effort: ProgrammeEffort,
    },
    PauseProgramme {
        paused: bool,
    },
    AnnounceProgramme,
    EndProgramme,
    CrossThreshold {
        test: bool,
    },
    Test,
    // Treaties and other people's programmes.
    JoinAccord {
        accord: NuclearAccord,
    },
    LeaveAccord {
        accord: NuclearAccord,
    },
    StayInAccord {
        accord: NuclearAccord,
    },
    SetInspectors {
        admitted: bool,
    },
    Renounce,
    Accuse {
        target: CountryId,
    },
    DemandInspectors {
        target: CountryId,
    },
    Bargain {
        target: CountryId,
        bargain: NuclearBargain,
    },
    /// Offer your own programme or arsenal for sale.
    OfferBargain {
        target: CountryId,
        bargain: NuclearBargain,
    },
    Raid {
        target: CountryId,
    },
    // The ladder and the order itself.
    Threaten {
        target: CountryId,
        step: NuclearStep,
    },
    Defuse {
        target: CountryId,
    },
    Prepare {
        target: CountryId,
        strike: NuclearStrike,
        leg: NuclearLeg,
    },
    /// The second, deliberate word.
    Launch,
    CancelLaunch,
    RecallBombers {
        flight: u64,
    },
    Answer {
        matter: u64,
        choice: NuclearChoice,
    },
}
impl NuclearOrder {
    /// A line for the record when nothing louder has been said.
    fn done(&self, content: &Content) -> String {
        match self {
            Self::SetBudget { budget } => {
                format!("Nuclear budget: {}.", budget.label().to_lowercase())
            }
            Self::SetOpenness { openness } => {
                format!("Nuclear secrecy: {}.", openness.label().to_lowercase())
            }
            Self::SetExports { exports } => format!(
                "Exports of nuclear goods: {}.",
                exports.label().to_lowercase()
            ),
            Self::SetDoctrine { real, .. } => format!(
                "New orders for the nuclear forces: {}.",
                real.label().to_lowercase()
            ),
            Self::SetAim { aim } => format!("Nuclear planning: {}.", aim.label().to_lowercase()),
            Self::SetAuthority { authority } => format!(
                "Who may order a launch: {}.",
                authority.label().to_lowercase()
            ),
            Self::Delegate { on: true } => {
                "Commanders may now answer a nuclear attack on their own.".into()
            }
            Self::Delegate { on: false } => {
                "Only the capital may order a nuclear launch again.".into()
            }
            Self::SetEffort { effort } => {
                format!("Weapons programme: {}.", effort.label().to_lowercase())
            }
            Self::PauseProgramme { paused: true } => "Work on nuclear weapons stops.".into(),
            Self::PauseProgramme { paused: false } => {
                "Work on nuclear weapons goes on again.".into()
            }
            Self::EndProgramme => "The weapons programme is closed.".into(),
            Self::DemandInspectors { target } => {
                format!("You ask {} to admit inspectors.", name(content, target))
            }
            Self::Prepare { target, .. } => format!(
                "The order to prepare a launch against {} goes out.",
                name(content, target)
            ),
            Self::Answer { choice, .. } => format!("Decided: {}.", choice.label().to_lowercase()),
            _ => "The order goes to the nuclear forces.".into(),
        }
    }
}
/// Strength one building programme adds.
pub const NUCLEAR_BLOCK: i32 = 2;
pub const MAX_NUCLEAR_WORKS: usize = 3;
/// Days between two changes of doctrine or authority.
pub const NUCLEAR_REFORM_DAYS: u32 = 180;

impl World {
    /// Price in millions. Poorer states pay less for the same rough thing, but far more
    /// of what they have.
    pub fn nuclear_work_price(
        &self,
        content: &Content,
        id: &CountryId,
        kind: NuclearWorkKind,
    ) -> i64 {
        let base: i64 = match kind {
            NuclearWorkKind::Build { leg } | NuclearWorkKind::Modernise { leg } => {
                let block = match leg {
                    NuclearLeg::Land => 900,
                    NuclearLeg::Sea => 1900,
                    NuclearLeg::Air => 700,
                };
                if matches!(kind, NuclearWorkKind::Build { .. }) {
                    block
                } else {
                    block * i64::from(4 + self.nuclear_nation(id).leg(leg).strength) / 12
                }
            }
            NuclearWorkKind::Warning => 1200,
            NuclearWorkKind::Shield => 4200,
            NuclearWorkKind::Civil => 1100,
        };
        let size = (self.gdp(content, id) * 80 / 1_500_000).clamp(0, 80);
        base * (20 + size) / 100
    }
    pub fn nuclear_work_days(kind: NuclearWorkKind) -> u32 {
        match kind {
            NuclearWorkKind::Build { leg } => match leg {
                NuclearLeg::Land => 540,
                NuclearLeg::Sea => 1080,
                NuclearLeg::Air => 360,
            },
            NuclearWorkKind::Modernise { .. } => 540,
            NuclearWorkKind::Warning => 540,
            NuclearWorkKind::Shield => 900,
            NuclearWorkKind::Civil => 720,
        }
    }
    fn nuclear_other(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<String, String> {
        if actor == target || !self.st().nations.contains_key(target) {
            return Err("Choose another government.".into());
        }
        Ok(name(content, target))
    }
    /// Treaties and memberships an order would break, as warnings.
    fn nuclear_breaches(
        &self,
        content: &Content,
        id: &CountryId,
        hits: impl Fn(&NuclearArticle) -> bool,
    ) -> Vec<String> {
        self.st()
            .statecraft
            .treaties
            .iter()
            .filter(|t| t.binds(id))
            .flat_map(|t| t.gives(id).iter().map(move |x| (t, x)))
            .filter_map(|(t, x)| match x {
                TreatyArticle::Nuclear(x) if hits(x) => Some(format!(
                    "Breaks your promise to {}: {}",
                    name(content, t.other(id)),
                    x.text().to_lowercase()
                )),
                _ => None,
            })
            .collect()
    }
    pub(in crate::strategy) fn nuclear_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &NuclearOrder,
    ) -> Result<Quote, String> {
        use NuclearOrder as O;
        let n = self.nuclear_nation(actor);
        let day = self.day;
        let mut q = Quote::default();
        let armed = || {
            if n.armed() {
                Ok(())
            } else {
                Err("You have no nuclear weapons.".to_string())
            }
        };
        let intact = || {
            if n.disarming.is_some() {
                Err("Your arsenal is being taken apart.".to_string())
            } else {
                Ok(())
            }
        };
        let open = self.competitive_rule(content, actor);
        match order {
            O::Work { kind } => {
                if n.works.len() >= MAX_NUCLEAR_WORKS {
                    return Err(format!(
                        "At most {MAX_NUCLEAR_WORKS} nuclear projects at once."
                    ));
                }
                if n.works.iter().any(|w| w.kind == *kind) {
                    return Err("This is already under way.".into());
                }
                let price = self.nuclear_work_price(content, actor, *kind);
                q.cash = Money(price);
                q.days = Some(Self::nuclear_work_days(*kind));
                q.influence = 5;
                match kind {
                    NuclearWorkKind::Build { leg } => {
                        armed()?;
                        intact()?;
                        if n.leg(*leg).strength + NUCLEAR_BLOCK > 100 {
                            return Err("This leg is as large as it can usefully be.".into());
                        }
                        q.lines.push(format!(
                            "+{NUCLEAR_BLOCK} strength: {}",
                            leg.label().to_lowercase()
                        ));
                        q.lines.push(format!(
                            "{} a year to keep",
                            money_text(upkeep_price(*leg) * i64::from(NUCLEAR_BLOCK))
                        ));
                        let after = n.total() + NUCLEAR_BLOCK;
                        q.lines.extend(self.nuclear_breaches(content, actor, |x| {
                            matches!(x, NuclearArticle::Limit { cap } if after > *cap)
                                || *x == NuclearArticle::Cut
                        }));
                        if n.member(NuclearAccord::NonProliferation) {
                            q.lines.push(
                                "Members of the non-proliferation treaty will protest".into(),
                            );
                        }
                    }
                    NuclearWorkKind::Modernise { leg } => {
                        armed()?;
                        intact()?;
                        let l = n.leg(*leg);
                        if l.strength == 0 {
                            return Err("You have nothing of this kind.".into());
                        }
                        if l.quality >= 95 {
                            return Err("This leg is as modern as any in the world.".into());
                        }
                        q.lines
                            .push("+20 quality: safer, and harder to destroy".into());
                    }
                    NuclearWorkKind::Warning => {
                        armed()?;
                        if n.warning >= 95 {
                            return Err("Nothing more can be seen from here.".into());
                        }
                        q.lines
                            .push("+12 early warning: more time, fewer false alarms".into());
                    }
                    NuclearWorkKind::Shield => {
                        if n.civil < 60 && !n.armed() {
                            return Err("Your industry could not build it.".into());
                        }
                        if n.shield >= 40 {
                            return Err("No defence can stop more than this.".into());
                        }
                        q.lines.push("+8% of an attack stopped".into());
                        q.lines.push(
                            "Rivals fear for their second strike: −4 opinion with armed powers"
                                .into(),
                        );
                        let after = n.shield + 8;
                        q.lines.extend(self.nuclear_breaches(content, actor, |x| {
                            *x == NuclearArticle::ShieldLimit && after > SHIELD_LIMIT
                        }));
                    }
                    NuclearWorkKind::Civil => {
                        if n.civil >= 98 {
                            return Err("There is no need for more.".into());
                        }
                        q.lines
                            .push("+8 civil nuclear industry, +2 energy capacity".into());
                        q.lines.push("A weapons programme would lean on it".into());
                    }
                }
            }
            O::Retire { leg } => {
                armed()?;
                let l = n.leg(*leg);
                if l.strength == 0 {
                    return Err("You have nothing of this kind.".into());
                }
                if n.total() <= NUCLEAR_BLOCK {
                    return Err("These are your last weapons. Give up the arsenal instead.".into());
                }
                let gone = l
                    .strength
                    .min((l.strength / 5).max(NUCLEAR_BLOCK))
                    .min(n.total() - 1);
                q.influence = 5;
                q.lines
                    .push(format!("−{gone} strength: {}", leg.label().to_lowercase()));
                q.lines.push(format!(
                    "Saves {} a year",
                    money_text(upkeep_price(*leg) * i64::from(gone))
                ));
                q.lines
                    .push("−2 world tension; the security services object".into());
            }
            O::SetPurpose { purpose } => {
                if n.policy.purpose == *purpose {
                    return Err("This is your policy already.".into());
                }
                if !n.armed() && *purpose != NuclearPurpose::Abolition && n.programme.is_none() {
                    return Err("You have no weapons to give a purpose.".into());
                }
                q.influence = 10;
                q.lines.push(
                    match purpose {
                        NuclearPurpose::Survival => "Weapons are kept only for national survival. Other countries expect this.",
                        NuclearPurpose::Allies => "Your promises to allies are believed more. +3 trust with those you protect",
                        NuclearPurpose::Standing => "+0.04 influence a day; opinion at home depends on the system of rule",
                        NuclearPurpose::Abolition => {
                            "+0.05 influence a day if your doctrine or your cuts bear it out, less if they do not"
                        }
                    }
                    .into(),
                );
            }
            O::SetBudget { budget } => {
                armed()?;
                if n.policy.budget == *budget {
                    return Err("This is the budget already.".into());
                }
                q.influence = 5;
                q.lines.push(
                    match budget {
                        NuclearBudget::Lean => "Saves a quarter of the upkeep. Readiness −12, and every leg slowly ages",
                        NuclearBudget::Steady => "Keeps everything as it is",
                        NuclearBudget::Generous => "Costs a third more. Readiness +6, and every leg slowly improves",
                    }
                    .into(),
                );
            }
            O::SetOpenness { openness } => {
                if n.policy.openness == *openness {
                    return Err("This is your policy already.".into());
                }
                q.influence = 5;
                q.lines.push(
                    match openness {
                        NuclearOpenness::Secret => "Foreign estimates of your weapons become vague. −3 trust with every government",
                        NuclearOpenness::Guarded => "Others know roughly what you have",
                        NuclearOpenness::Open => "Others know what you have. +2 trust with every government",
                    }
                    .into(),
                );
                if n.undeclared {
                    return Err("Nobody outside knows of your weapons. A test or an announcement comes first.".into());
                }
            }
            O::SetExports { exports } => {
                if n.policy.exports == *exports {
                    return Err("This is your policy already.".into());
                }
                q.influence = 5;
                q.lines.push(
                    match exports {
                        NuclearExports::Loose => "Companies sell what they like: +10 on the side of any deal on secret help, −0.04 influence a day",
                        NuclearExports::Ordinary => "The usual licences",
                        NuclearExports::Strict => "No part leaves without a signature. Secret help is ruled out",
                    }
                    .into(),
                );
            }
            O::Protect { ally, covered } => {
                let them = self.nuclear_other(content, actor, ally)?;
                armed()?;
                let held = n.policy.umbrella.contains(ally);
                if held == *covered {
                    return Err(if held {
                        format!("You protect {them} already.")
                    } else {
                        format!("You have promised {them} nothing.")
                    });
                }
                q.influence = if *covered { 25 } else { 10 };
                if *covered {
                    if !self.st().has_pact(actor, ally, Pact::Alliance) {
                        return Err(format!("{them} is not your ally."));
                    }
                    if self.nuclear_power(content, ally) {
                        return Err(format!("{them} has weapons of its own."));
                    }
                    q.lines.push("+8 opinion and +6 trust. They have less reason to build weapons of their own".into());
                    q.lines
                        .push("If they are struck, you must answer or be known for it".into());
                } else {
                    q.lines.push(
                        "−15 opinion, −12 trust. They may look for weapons of their own".into(),
                    );
                }
            }
            O::Host { place, stationed } => {
                armed()?;
                let held = n.policy.hosts.contains(place);
                if held == *stationed {
                    return Err(if held {
                        "Your weapons are there already.".into()
                    } else {
                        "You have no weapons there.".into()
                    });
                }
                let there = target_name(content, place);
                q.influence = 20;
                if *stationed {
                    let host = CountryId(place.clone());
                    if let Some(m) = self.st().minors.get(place) {
                        if m.sphere.as_ref() != Some(actor) {
                            return Err(format!("{there} does not follow you."));
                        }
                        if self.nuclear_smaller_state(place).is_some() {
                            return Err(format!("{there} has weapons of its own."));
                        }
                    } else {
                        self.nuclear_other(content, actor, &host)?;
                        if !self.st().has_pact(actor, &host, Pact::Alliance) {
                            return Err(format!("{there} is not your ally."));
                        }
                        let mut a = Acceptance::default();
                        a.add("Weapons on their soil", -30);
                        a.add("Opinion of you", self.st().opinion(actor, &host) / 3);
                        a.add("Trust in your word", self.trust(&host, actor) / 4);
                        let fear = self
                            .nuclear_bogey(&host)
                            .filter(|b| b != actor)
                            .map_or(0, |b| -self.st().opinion(&host, &b));
                        a.add("Fear of a nuclear rival", (fear / 3).clamp(0, 25));
                        if self.competitive_rule(content, &host) {
                            a.add("Protest in the streets", -8);
                        }
                        if host != self.player {
                            q.acceptance = Some(a);
                        } else {
                            return Err("They would have to ask you.".into());
                        }
                    }
                    q.lines
                        .push("Your promise to protect them is believed more".into());
                    q.lines
                        .push("+4 world tension; rivals nearby are alarmed".into());
                } else {
                    q.lines
                        .push("−3 world tension. Your promise to them is believed less".into());
                }
            }
            O::ExpelWeapons { owner } => {
                let them = self.nuclear_other(content, actor, owner)?;
                if !self.nuclear_nation(owner).policy.hosts.contains(&actor.0) {
                    return Err(format!("{them} keeps no weapons on your soil."));
                }
                q.influence = 15;
                q.lines.push(format!("−15 opinion with {them}"));
                q.lines
                    .push(if open { "+3 approval" } else { "+2 prestige" }.into());
            }
            O::SetDoctrine { declared, real } => {
                armed()?;
                if n.declared == *declared && n.doctrine == *real {
                    return Err("This is your doctrine already.".into());
                }
                if n.next_reform > day {
                    return Err(format!(
                        "Staffs need time: no new doctrine or authority before {}.",
                        spelled(n.next_reform)
                    ));
                }
                q.influence = 15;
                q.lines.push(format!(
                    "The world hears: {}",
                    declared.label().to_lowercase()
                ));
                if declared != real {
                    q.lines.push(format!(
                        "The officers are told: {}",
                        real.label().to_lowercase()
                    ));
                    q.lines
                        .push("If the difference leaks: −14 trust with every government".into());
                }
                q.lines.push(real.about().into());
                if declared.first() {
                    q.lines.extend(
                        self.nuclear_breaches(content, actor, |x| *x == NuclearArticle::NoFirstUse),
                    );
                }
            }
            O::SetAim { aim } => {
                armed()?;
                if n.aim == *aim {
                    return Err("This is the plan already.".into());
                }
                if n.next_reform > day {
                    return Err(format!(
                        "Staffs need time: no change before {}.",
                        spelled(n.next_reform)
                    ));
                }
                q.influence = 10;
                q.lines.push(aim.about().into());
            }
            O::SetAuthority { authority } => {
                armed()?;
                if n.authority == *authority {
                    return Err("This is the rule already.".into());
                }
                if n.next_reform > day {
                    return Err(format!(
                        "Staffs need time: no change before {}.",
                        spelled(n.next_reform)
                    ));
                }
                let regime = self.governing_regime(content, actor)?;
                if !authority_fits(*authority, regime) {
                    return Err(format!("{} cannot live with this rule.", regime.label()));
                }
                q.influence = 20;
                q.lines.push(authority.about().into());
                q.lines.push(format!(
                    "{} to act; {}% base risk of refusal",
                    span_days(authority.days()),
                    authority.refusal()
                ));
                q.lines.push(
                    match (authority, open) {
                        (LaunchAuthority::Council, _) => {
                            "Officers are pleased, and stronger: a coup grows likelier"
                        }
                        (LaunchAuthority::Leader, true) => {
                            "−3 approval: too much power for one person"
                        }
                        (LaunchAuthority::Leader, false) => "The inner circle distrusts it",
                        (LaunchAuthority::Cabinet, _) => {
                            "+2 approval; the security services think it slow"
                        }
                        _ => "Little noticed outside the ministries",
                    }
                    .into(),
                );
            }
            O::Delegate { on } => {
                armed()?;
                if n.delegated == *on {
                    return Err("This is the rule already.".into());
                }
                q.influence = 10;
                q.lines.push(
                    if *on {
                        "Commanders may answer an attack even if the capital is gone"
                    } else {
                        "Only the capital may give the order again"
                    }
                    .into(),
                );
                if *on {
                    q.lines.push(
                        "False alarms become far more dangerous, and officers more powerful".into(),
                    );
                }
            }
            O::SetAlert { alert } => {
                armed()?;
                if n.alert == *alert {
                    return Err("Your forces stand at this level already.".into());
                }
                if n.disarming.is_some() && *alert > NuclearAlert::Calm {
                    intact()?;
                }
                if *alert == NuclearAlert::Brink && n.prepared.is_none() {
                    return Err(
                        "Forces are made ready to launch only for an order in preparation.".into(),
                    );
                }
                q.influence = if *alert > n.alert { 10 } else { 0 };
                q.lines.push("Every government sees it".into());
                if *alert >= NuclearAlert::High {
                    q.lines.push(
                        "Costs money and approval each month, and accidents become likelier".into(),
                    );
                }
                if *alert > n.alert {
                    q.lines
                        .push(format!("+{} world tension", 3 * *alert as i32));
                }
            }
            O::StartProgramme {
                open: public,
                cover,
            } => {
                if n.armed() {
                    return Err("You have nuclear weapons already.".into());
                }
                if n.programme.is_some() {
                    return Err("A programme exists already.".into());
                }
                if let Some(o) = &self.nation(actor).overlord {
                    return Err(format!("{} would never allow it.", name(content, o)));
                }
                if *cover && n.civil < 10 {
                    return Err("You have no civil industry to hide behind.".into());
                }
                q.influence = 40;
                q.lines.push(format!(
                    "{} a year at a steady pace",
                    money_text(self.programme_price(content, actor, ProgrammeEffort::Steady))
                ));
                q.lines
                    .push("Six to twelve years of work in four stages".into());
                if n.civil < CIVIL_NEEDED {
                    q.lines.push(format!(
                        "Needs a civil industry of {CIVIL_NEEDED} later; yours is {}",
                        n.civil
                    ));
                }
                if n.member(NuclearAccord::NonProliferation) {
                    q.lines.push(
                        "Breaks the non-proliferation treaty. If it comes out, expect sanctions"
                            .into(),
                    );
                } else {
                    q.lines.push("Once it is known, expect sanctions".into());
                }
                if *public {
                    q.lines.push("Announced to the world today".into());
                }
                q.lines.extend(self.nuclear_breaches(content, actor, |x| {
                    matches!(x, NuclearArticle::Freeze | NuclearArticle::GiveUp)
                }));
            }
            O::SetEffort { effort } => {
                let p = n.programme.as_ref().ok_or("You have no programme.")?;
                if p.effort == *effort {
                    return Err("This is the pace already.".into());
                }
                q.influence = 5;
                q.lines.push(format!(
                    "{} a year",
                    money_text(self.programme_price(content, actor, *effort))
                ));
                if *effort == ProgrammeEffort::Crash {
                    q.lines.push("Much easier to notice".into());
                }
            }
            O::PauseProgramme { paused } => {
                let p = n.programme.as_ref().ok_or("You have no programme.")?;
                if p.frozen == *paused {
                    return Err(if *paused {
                        "The work has stopped already."
                    } else {
                        "The work goes on already."
                    }
                    .into());
                }
                q.influence = 10;
                if *paused {
                    q.lines.push("Costs stop. What was built stays".into());
                } else {
                    q.lines.push("Work and costs begin again".into());
                    q.lines.extend(
                        self.nuclear_breaches(content, actor, |x| *x == NuclearArticle::Freeze),
                    );
                }
            }
            O::AnnounceProgramme => {
                let p = n.programme.as_ref().ok_or("You have no programme.")?;
                if p.open {
                    return Err("The world knows already.".into());
                }
                q.influence = 10;
                q.lines
                    .push("+4 approval; every other government is alarmed".into());
            }
            O::EndProgramme => {
                let p = n.programme.as_ref().ok_or("You have no programme.")?;
                q.influence = 5;
                q.lines.push("Everything built so far is lost".into());
                if p.exposed || p.open {
                    q.lines.push("+3 prestige, −4 world tension".into());
                }
                q.lines
                    .push("Sanctions over the programme lose their reason".into());
            }
            O::CrossThreshold { test } => {
                let p = n.programme.as_ref().ok_or("You have no programme.")?;
                if p.stage != ProgrammeStage::Threshold {
                    return Err("The programme is not ready for its last step.".into());
                }
                if p.frozen {
                    return Err("The programme is paused.".into());
                }
                q.influence = 40;
                q.lines
                    .push("You become a nuclear power, with a handful of weapons".into());
                if *test {
                    q.lines.push(
                        "+16 world tension, +12 infamy, −10 opinion or worse everywhere".into(),
                    );
                    q.lines
                        .push("Many governments will impose sanctions".into());
                } else {
                    q.lines
                        .push("Nobody is told. An untested weapon frightens fewer people".into());
                }
                if n.member(NuclearAccord::NonProliferation) {
                    q.lines.push("Breaks the non-proliferation treaty".into());
                }
            }
            O::Test => {
                armed()?;
                intact()?;
                if n.last_test.is_some_and(|d| d.units() + 360 > day.units()) {
                    return Err("The last test was less than a year ago.".into());
                }
                q.influence = 25;
                q.cash = Money(self.bps(content, actor, 2).max(20));
                q.lines.push("+6 quality for every leg".into());
                q.lines.push(format!(
                    "+{} infamy, −10 opinion or worse everywhere",
                    if n.tested { 6 } else { 12 }
                ));
                if n.standing(NuclearAccord::TestBan).stage >= AccordStage::Signed {
                    q.lines.push("Breaks the test ban you signed".into());
                }
                q.lines.extend(
                    self.nuclear_breaches(content, actor, |x| *x == NuclearArticle::NoTests),
                );
            }
            O::JoinAccord { accord } => {
                let s = n.standing(*accord);
                if s.stage == AccordStage::Member {
                    return Err("You are a member already.".into());
                }
                if *accord == NuclearAccord::NonProliferation
                    && n.armed()
                    && !RECOGNISED_POWERS.contains(&actor.0.as_str())
                {
                    return Err(
                        "The treaty is closed to new nuclear powers. Give up the weapons first."
                            .into(),
                    );
                }
                q.influence = 20;
                q.lines.push(accord.about().into());
                q.lines.push("+2 prestige, −2 world tension".into());
                if n.programme.as_ref().is_some_and(|p| !p.frozen)
                    && *accord == NuclearAccord::NonProliferation
                {
                    q.lines.push(
                        "Your programme would break it, and inspectors would be inside".into(),
                    );
                }
            }
            O::LeaveAccord { accord } => {
                let s = n.standing(*accord);
                if s.stage == AccordStage::Outside {
                    return Err("You are not bound by it.".into());
                }
                if s.leaving.is_some() {
                    return Err("You have given notice already.".into());
                }
                q.influence = 30;
                q.days = Some(ACCORD_NOTICE_DAYS);
                q.lines.push(format!(
                    "Notice of {ACCORD_NOTICE_DAYS} days, for everyone to read"
                ));
                q.lines
                    .push("−8 trust and −6 opinion with every member, +6 infamy".into());
            }
            O::StayInAccord { accord } => {
                if n.standing(*accord).leaving.is_none() {
                    return Err("You have given no notice.".into());
                }
                q.lines
                    .push("The notice is withdrawn. +2 trust with every government".into());
            }
            O::SetInspectors { admitted } => {
                if n.policy.inspectors == *admitted {
                    return Err(if *admitted {
                        "Inspectors are here already."
                    } else {
                        "No inspectors are here."
                    }
                    .into());
                }
                q.influence = if *admitted { 5 } else { 10 };
                if *admitted {
                    q.lines
                        .push("They go where they ask, and find what there is".into());
                } else {
                    q.lines.push("+5 infamy, and a reason for sanctions".into());
                    q.lines.extend(
                        self.nuclear_breaches(content, actor, |x| {
                            *x == NuclearArticle::Inspections
                        }),
                    );
                }
            }
            O::Renounce => {
                armed()?;
                intact()?;
                q.influence = 40;
                q.days = Some(DISARMAMENT_DAYS);
                q.lines.push(
                    "Every weapon is taken apart within three years, under inspection".into(),
                );
                q.lines
                    .push("+8 prestige, +10 opinion and +6 trust with every government".into());
                q.lines
                    .push("The security services will not forgive it soon".into());
                if !n.policy.umbrella.is_empty() {
                    q.lines
                        .push("Those you protect lose their protection".into());
                }
            }
            O::Accuse { target } => {
                let them = self.nuclear_other(content, actor, target)?;
                if self.programme_suspicion(actor, target) < EXPOSE_AT {
                    return Err(format!("You cannot prove anything against {them}."));
                }
                if self
                    .nuclear_nation(target)
                    .programme
                    .as_ref()
                    .is_none_or(|p| p.exposed || p.frozen)
                {
                    return Err("The world knows already.".into());
                }
                q.influence = 20;
                q.lines.push(format!(
                    "The programme of {them} becomes everybody's business"
                ));
                q.lines
                    .push("A reason for sanctions, a council case and a ground for war".into());
            }
            O::DemandInspectors { target } => {
                let them = self.nuclear_other(content, actor, target)?;
                let t = self.nuclear_nation(target);
                if t.policy.inspectors {
                    return Err(format!("Inspectors already go where they like in {them}."));
                }
                if RECOGNISED_POWERS.contains(&target.0.as_str()) {
                    return Err(format!("The treaty asks no inspections of {them}."));
                }
                if self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.cooldown_until)
                    .is_some_and(|d| d > day)
                {
                    return Err(format!("{them} has only just answered you."));
                }
                q.influence = 15;
                q.lines
                    .push("If they refuse, it is a reason for sanctions".into());
                q.lines.push(format!(
                    "Likely answer: {}",
                    if self.would_admit_inspectors(content, target, actor) {
                        "they let them in"
                    } else {
                        "they refuse"
                    }
                ));
            }
            O::Bargain { target, bargain } | O::OfferBargain { target, bargain } => {
                let them = self.nuclear_other(content, actor, target)?;
                let buying = matches!(order, O::Bargain { .. });
                let (from, to) = if buying {
                    (actor, target)
                } else {
                    (target, actor)
                };
                if !(0..=3).contains(&bargain.aid) {
                    return Err("Aid comes in three sizes.".into());
                }
                let seller = self.nuclear_nation(to);
                match bargain.ask {
                    NuclearAsk::Inspectors if seller.policy.inspectors => {
                        return Err("Inspectors are inside already.".into());
                    }
                    NuclearAsk::Freeze if seller.programme.as_ref().is_none_or(|p| p.frozen) => {
                        return Err("There is no work to freeze.".into());
                    }
                    NuclearAsk::GiveUp
                        if !seller.armed() && seller.programme.is_none()
                            || seller.disarming.is_some() =>
                    {
                        return Err("There is nothing left to give up.".into());
                    }
                    _ => {}
                }
                if buying
                    && seller.programme.is_some()
                    && !seller.exposed_programme()
                    && self.programme_suspicion(actor, target) < SUSPECT_AT
                {
                    return Err(format!("You know of nothing in {them} to bargain about."));
                }
                if bargain.lift && self.st().trade.case(from, to).is_none() {
                    return Err("There are no sanctions to lift.".into());
                }
                if bargain.guarantee {
                    self.nuclear_article_legal(content, from, to, &NuclearArticle::Guarantee)?;
                }
                if self.st().at_war(from, to) {
                    return Err(format!("You are at war with {them}."));
                }
                if self.st().statecraft.treaties_between(from, to).count() >= TREATIES_PER_PAIR
                    || [from, to].iter().any(|c| {
                        self.st()
                            .statecraft
                            .treaties
                            .iter()
                            .filter(|t| t.binds(c))
                            .count()
                            >= MAX_TREATIES
                    })
                {
                    return Err("There are too many treaties to look after already.".into());
                }
                if self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.cooldown_until)
                    .is_some_and(|d| d > day)
                {
                    return Err(format!("{them} has only just answered you."));
                }
                q.influence = 25;
                let paid = self.bargain_cash(content, from, to, bargain.aid);
                if buying {
                    q.cash = Money(paid);
                    q.acceptance = Some(self.bargain_acceptance(content, actor, target, bargain));
                    q.lines
                        .push(format!("They would {}", lower(bargain.ask.label())));
                } else {
                    q.acceptance = Some(self.bargain_interest(content, target, actor, bargain));
                    q.lines
                        .push(format!("You would {}", lower(bargain.ask.label())));
                    if paid > 0 {
                        q.lines.push(format!("+{} at once", money_text(paid)));
                    }
                }
                if bargain.lift {
                    q.lines.push("The sanctions end".into());
                }
                if bargain.guarantee {
                    q.lines
                        .push("A promise of nuclear protection for ten years or longer".into());
                }
            }
            O::Raid { target } => {
                let them = self.nuclear_other(content, actor, target)?;
                if self.programme_suspicion(actor, target) < SUSPECT_AT
                    || self.nuclear_nation(target).programme.is_none()
                {
                    return Err(format!("You know of nothing to bomb in {them}."));
                }
                if self.st().has_pact(actor, target, Pact::Alliance) {
                    return Err(format!("{them} is your ally."));
                }
                if self.nation(actor).air < 15 {
                    return Err("Your air force is too small for this.".into());
                }
                if let Some(o) = &self.nation(actor).overlord {
                    return Err(format!("{} decides your foreign wars.", name(content, o)));
                }
                if self
                    .st()
                    .relation(actor, target)
                    .and_then(|r| r.truce_until)
                    .is_some_and(|d| d > day)
                {
                    return Err(format!("A truce with {them} is in force."));
                }
                let proven = self.offence_proof(target, NuclearOffenceKind::Programme) >= 6;
                q.influence = 40;
                q.lines.push(format!(
                    "{}% chance to throw the work back by years",
                    self.nuclear_raid_chance(actor, target)
                ));
                q.lines.push(format!(
                    "+{} infamy, +12 world tension, −45 opinion with {them}",
                    if proven { 6 } else { 14 }
                ));
                q.lines.push("They may answer with war".into());
            }
            O::Threaten { target, step } => {
                let them = self.nuclear_other(content, actor, target)?;
                armed()?;
                intact()?;
                if n.undeclared {
                    return Err("Nobody can fear weapons you do not admit to.".into());
                }
                if *step > NuclearStep::Ultimatum {
                    return Err("The higher steps need an order to prepare a launch.".into());
                }
                if !self.nuclear_quarrel(actor, target) {
                    return Err(format!("You have no crisis and no war with {them}."));
                }
                let standing = self.nuclear_standoff(actor, target);
                let reached = standing.map_or(-1, |s| s.step as i32);
                if *step as i32 > reached + 1 {
                    return Err(format!(
                        "First comes: {}.",
                        NuclearStep::ALL[(reached + 1) as usize]
                            .label()
                            .to_lowercase()
                    ));
                }
                if *step as i32 <= reached {
                    return Err("The standoff has passed this step already.".into());
                }
                if standing.is_some_and(|s| {
                    &s.by == actor && s.since.units() + NUCLEAR_STEP_DAYS > day.units()
                }) {
                    return Err(format!(
                        "Give them time to answer: {NUCLEAR_STEP_DAYS} days between steps."
                    ));
                }
                q.influence = [15, 25, 45][*step as usize];
                q.lines.push(step.about().into());
                let fear = self.nuclear_fear(content, actor, target, *step);
                q.lines.push(format!(
                    "Likely answer: {}",
                    match fear.score() {
                        15.. => "they give ground",
                        -10..15 => "hard to say",
                        _ => "they stand firm",
                    }
                ));
                let shame = [2, 4, 10][*step as usize]
                    * if self.nuclear_nation(target).armed() {
                        1
                    } else {
                        2
                    };
                q.lines.push(format!(
                    "+{shame} infamy, +{} world tension",
                    [3, 6, 12][*step as usize]
                ));
                if !n.declared.first() && *step == NuclearStep::Ultimatum {
                    q.lines
                        .push("You promised never to strike first: −8 trust everywhere".into());
                }
            }
            O::Defuse { target } => {
                self.nuclear_other(content, actor, target)?;
                if self.nuclear_standoff(actor, target).is_none() {
                    return Err("There is no nuclear standoff to end.".into());
                }
                q.influence = if self.nuclear_hotline(actor, target) {
                    5
                } else {
                    20
                };
                q.acceptance = Some(self.nuclear_defusal(content, actor, target));
                q.lines.push(
                    "Both sides stand down. Nobody has lost: +2 prestige each, −10 world tension"
                        .into(),
                );
            }
            O::Prepare {
                target,
                strike,
                leg,
            } => {
                let them = self.nuclear_other(content, actor, target)?;
                armed()?;
                intact()?;
                if n.prepared.is_some() {
                    return Err("Another launch is being prepared.".into());
                }
                if let Some(d) = n.refused_until {
                    return Err(format!(
                        "Nobody will take such an order before {}.",
                        spelled(d)
                    ));
                }
                if n.leg(*leg).strength == 0 {
                    return Err("You have nothing of this kind.".into());
                }
                let struck = self.nu().strikes.iter().any(|r| {
                    &r.by == target && &r.target == actor && r.day.units() + 60 >= day.units()
                });
                let war = self.st().at_war(actor, target);
                match strike {
                    NuclearStrike::Demonstration => {
                        if !war
                            && self
                                .nuclear_standoff(actor, target)
                                .is_none_or(|s| s.step < NuclearStep::Ultimatum)
                        {
                            return Err("A demonstration follows an ultimatum or a war.".into());
                        }
                    }
                    _ if !war => return Err(format!("You are not at war with {them}.")),
                    NuclearStrike::General if n.total() < 6 && !struck => {
                        return Err("Your arsenal is too small for this.".into());
                    }
                    _ => {}
                }
                if !n.doctrine.first() && !struck {
                    return Err(format!(
                        "Your officers' orders forbid it: {}. Change the doctrine first.",
                        n.doctrine.label().to_lowercase()
                    ));
                }
                q.influence = 60;
                q.days = Some(n.authority.days());
                q.lines
                    .push("Nothing is fired yet. You will be asked again.".into());
                q.lines
                    .push("Every government sees your forces made ready: +9 world tension".into());
            }
            O::Launch => {
                let p = n.prepared.as_ref().ok_or("No launch has been prepared.")?;
                if p.ready > day {
                    return Err(format!(
                        "The order cannot be carried out before {}.",
                        spelled(p.ready)
                    ));
                }
                if !self.st().at_war(actor, &p.target) && p.strike != NuclearStrike::Demonstration {
                    return Err("The war is over.".into());
                }
                let f = self.nuclear_forecast(content, actor, &p.target, p.strike, p.leg);
                q.lines.push(format!(
                    "{}% chance that the order is refused",
                    f.refusal.score().clamp(2, 92)
                ));
                q.lines.push("This cannot be undone".into());
            }
            O::CancelLaunch => {
                n.prepared.as_ref().ok_or("No launch has been prepared.")?;
                q.lines
                    .push("−4 world tension. Nobody will think less of you".into());
            }
            O::RecallBombers { flight } => {
                if !self
                    .nu()
                    .flights
                    .iter()
                    .any(|f| f.id == *flight && &f.by == actor)
                {
                    return Err("There are no bombers to call back.".into());
                }
                q.lines
                    .push("They turn round. Everyone will know how close it was".into());
            }
            O::Answer { matter, choice } => {
                let m = self
                    .nu()
                    .matters
                    .iter()
                    .find(|m| m.id == *matter && &m.to == actor)
                    .ok_or("This has been settled already.")?;
                let choices = self.nuclear_choices(content, m);
                let (_, text) = choices
                    .iter()
                    .find(|(c, _)| c == choice)
                    .ok_or("This is not one of the answers.")?;
                q.lines.push(text.clone());
            }
        }
        Ok(q)
    }
    /// Why the other side would pay for your promise.
    pub fn bargain_interest(
        &self,
        content: &Content,
        buyer: &CountryId,
        seller: &CountryId,
        bargain: &NuclearBargain,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let worth = |x| self.nuclear_article_points(content, seller, buyer, &x, false);
        a.add(
            bargain.ask.label(),
            match bargain.ask {
                NuclearAsk::Inspectors => 8,
                NuclearAsk::Freeze => worth(NuclearArticle::Freeze),
                NuclearAsk::GiveUp => worth(NuclearArticle::GiveUp) + 10,
            },
        );
        if bargain.lift {
            let held = self
                .st()
                .trade
                .case(buyer, seller)
                .map_or(0, |c| c.measures.len() as i32);
            a.add("Lifting their sanctions", -2 * held);
        }
        a.add("The aid you ask", -7 * bargain.aid);
        if bargain.guarantee {
            a.add(
                "The protection you ask",
                self.nuclear_article_points(
                    content,
                    buyer,
                    seller,
                    &NuclearArticle::Guarantee,
                    true,
                ),
            );
        }
        a.add("Opinion of you", self.st().opinion(buyer, seller) / 8);
        a.add("Trust in your word", self.trust(buyer, seller) / 5);
        a
    }
    pub(super) fn would_admit_inspectors(
        &self,
        content: &Content,
        id: &CountryId,
        from: &CountryId,
    ) -> bool {
        let n = self.nuclear_nation(id);
        let hiding = n.armed() || n.programme.as_ref().is_some_and(|p| !p.frozen);
        let v = if hiding { -34 } else { 4 } - self.assertiveness(content, id) / 4
            + self.st().opinion(id, from) / 5
            + 5 * self.st().trade.against(id).count() as i32
            + if n.member(NuclearAccord::NonProliferation) {
                10
            } else {
                0
            };
        v >= 0
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn nuclear_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &NuclearOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        use NuclearOrder as O;
        let day = self.day;
        let me = name(content, id);
        let heard = self.nuclear_events_heard(id);
        let reform = later(day, NUCLEAR_REFORM_DAYS);
        let agreed = quote.acceptance.as_ref().is_none_or(Acceptance::accepted);
        let all: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        let security = MemoryTopic::Group(GroupKind::Security);
        match order {
            O::Work { kind } => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Nuclear works", true);
                let ready = later(day, quote.days.unwrap_or(1));
                self.nun_mut(id).works.push(NuclearWork {
                    kind: *kind,
                    started: day,
                    ready,
                });
                match kind {
                    NuclearWorkKind::Shield => {
                        for o in &all {
                            if self.nuclear_nation(o).armed()
                                && !self.st().has_pact(id, o, Pact::Alliance)
                            {
                                self.st_mut().shift_opinion(id, o, -4);
                            }
                        }
                    }
                    NuclearWorkKind::Build { .. } => self.shift_tension(2),
                    _ => {}
                }
                self.event(id, false, format!("{}: work begins.", kind.label()));
            }
            O::Retire { leg } => {
                let n = self.nun_mut(id);
                let total = n.total();
                let l = &mut n.legs[*leg as usize];
                l.strength -= l
                    .strength
                    .min((l.strength / 5).max(NUCLEAR_BLOCK))
                    .min(total - 1);
                self.shift_tension(-2);
                self.group_remember(id, security, -4, 720, "Weapons taken out of service");
                self.world_news(
                    &[id],
                    &format!(
                        "{me} takes nuclear weapons out of service: {}.",
                        leg.label().to_lowercase()
                    ),
                );
            }
            O::SetPurpose { purpose } => {
                self.nun_mut(id).policy.purpose = *purpose;
                if *purpose == NuclearPurpose::Allies {
                    for c in self.nuclear_nation(id).policy.umbrella.clone() {
                        self.shift_trust(&c, id, 3);
                    }
                }
                self.world_news(
                    &[id],
                    &format!(
                        "{me} sets out what its nuclear policy is for: {}.",
                        purpose.label().to_lowercase()
                    ),
                );
            }
            O::SetBudget { budget } => self.nun_mut(id).policy.budget = *budget,
            O::SetOpenness { openness } => {
                self.nun_mut(id).policy.openness = *openness;
                let shift = match openness {
                    NuclearOpenness::Secret => -3,
                    NuclearOpenness::Guarded => 0,
                    NuclearOpenness::Open => 2,
                };
                for o in &all {
                    self.shift_trust(o, id, shift);
                }
            }
            O::SetExports { exports } => {
                self.nun_mut(id).policy.exports = *exports;
                if *exports == NuclearExports::Strict {
                    self.settle_offences(id, NuclearOffenceKind::Help);
                }
            }
            O::Protect { ally, covered } => {
                let list = &mut self.nun_mut(id).policy.umbrella;
                list.retain(|c| c != ally);
                if *covered {
                    list.push(ally.clone());
                    list.sort();
                }
                self.st_mut()
                    .shift_opinion(id, ally, if *covered { 8 } else { -15 });
                self.shift_trust(ally, id, if *covered { 6 } else { -12 });
                let them = name(content, ally);
                self.world_news(
                    &[id, ally],
                    &if *covered {
                        format!("{me} promises {them} the protection of its nuclear weapons.")
                    } else {
                        format!("{me} withdraws its nuclear protection from {them}.")
                    },
                );
            }
            O::Host { place, stationed } => {
                let there = target_name(content, place);
                if *stationed && !agreed {
                    self.event(
                        id,
                        false,
                        format!("{there} does not want your weapons on its soil."),
                    );
                    let host = CountryId(place.clone());
                    if self.st().nations.contains_key(&host) {
                        self.st_mut().shift_opinion(id, &host, -5);
                    }
                    return Ok(());
                }
                let list = &mut self.nun_mut(id).policy.hosts;
                list.retain(|c| c != place);
                if *stationed {
                    list.push(place.clone());
                    list.sort();
                }
                self.shift_tension(if *stationed { 4 } else { -3 });
                if *stationed {
                    for o in &all {
                        if self.nuclear_nation(o).armed() && self.st().opinion(id, o) < 0 {
                            self.st_mut().shift_opinion(id, o, -6);
                        }
                    }
                }
                self.world_news(
                    &[id],
                    &if *stationed {
                        format!("{me} stations nuclear weapons in {there}.")
                    } else {
                        format!("{me} brings its nuclear weapons home from {there}.")
                    },
                );
            }
            O::ExpelWeapons { owner } => {
                self.nun_mut(owner).policy.hosts.retain(|c| c != &id.0);
                self.st_mut().shift_opinion(id, owner, -15);
                if self.competitive_rule(content, id) {
                    self.shift_approval(id, 3);
                } else {
                    self.nation_mut(id).gain_prestige(2);
                }
                let them = name(content, owner);
                self.world_news(
                    &[id, owner],
                    &format!("{me} sends the nuclear weapons of {them} home."),
                );
            }
            O::SetDoctrine { declared, real } => {
                let before = self.nuclear_nation(id).declared;
                let n = self.nun_mut(id);
                n.declared = *declared;
                n.doctrine = *real;
                n.next_reform = reform;
                if before != *declared {
                    let shift = before.menace() - declared.menace();
                    for o in &all {
                        self.st_mut().shift_opinion(id, o, (shift / 5).clamp(-5, 5));
                    }
                    self.shift_tension(-shift / 5);
                    for c in self.nuclear_nation(id).policy.umbrella.clone() {
                        if *declared == NuclearDoctrine::RetaliationOnly {
                            self.shift_trust(&c, id, -8);
                        }
                    }
                    self.world_news(
                        &[id],
                        &format!(
                            "{me} declares a new nuclear doctrine: {}.",
                            declared.label().to_lowercase()
                        ),
                    );
                }
            }
            O::SetAim { aim } => {
                let n = self.nun_mut(id);
                n.aim = *aim;
                n.next_reform = reform;
                self.shift_tension(if *aim == NuclearAim::Warfighting {
                    4
                } else {
                    -3
                });
            }
            O::SetAuthority { authority } => {
                let n = self.nun_mut(id);
                n.authority = *authority;
                n.next_reform = reform;
                let open = self.competitive_rule(content, id);
                match authority {
                    LaunchAuthority::Council => {
                        self.group_remember(
                            id,
                            security,
                            10,
                            1095,
                            "Officers hold the nuclear key",
                        );
                        self.group_remember(
                            id,
                            MemoryTopic::Loyalty,
                            -8,
                            1095,
                            "Officers hold the nuclear key",
                        );
                    }
                    LaunchAuthority::Leader if open => self.shift_approval(id, -3),
                    LaunchAuthority::Leader => {
                        self.group_remember(
                            id,
                            MemoryTopic::Loyalty,
                            -4,
                            720,
                            "One person holds the nuclear key",
                        );
                    }
                    LaunchAuthority::Cabinet => {
                        self.shift_approval(id, 2);
                        self.group_remember(
                            id,
                            security,
                            -5,
                            720,
                            "Too many hands on the nuclear key",
                        );
                    }
                    _ => {}
                }
            }
            O::Delegate { on } => {
                self.nun_mut(id).delegated = *on;
                self.group_remember(
                    id,
                    security,
                    if *on { 6 } else { -4 },
                    720,
                    "Who may fire without the capital",
                );
            }
            O::SetAlert { alert } => self.set_nuclear_alert(content, id, *alert),
            O::StartProgramme { open, cover } => {
                self.nun_mut(id).programme = Some(NuclearProgramme {
                    stage: ProgrammeStage::Study,
                    progress: 0,
                    effort: ProgrammeEffort::Steady,
                    open: false,
                    cover: *cover,
                    frozen: false,
                    help: None,
                    started: day,
                    known: BTreeMap::new(),
                    exposed: false,
                });
                if *open {
                    self.announce_nuclear_programme(content, id);
                } else {
                    self.event(
                        id,
                        false,
                        "A small circle begins work. Nothing is written down.".to_string(),
                    );
                }
            }
            O::SetEffort { effort } => {
                if let Some(p) = self.nun_mut(id).programme.as_mut() {
                    p.effort = *effort;
                }
            }
            O::PauseProgramme { paused } => {
                let known = self.nuclear_nation(id).exposed_programme();
                if let Some(p) = self.nun_mut(id).programme.as_mut() {
                    p.frozen = *paused;
                }
                if known {
                    self.shift_tension(if *paused { -4 } else { 6 });
                    self.world_news(
                        &[id],
                        &if *paused {
                            format!("{me} halts work on nuclear weapons.")
                        } else {
                            format!("{me} takes up work on nuclear weapons again.")
                        },
                    );
                }
            }
            O::AnnounceProgramme => self.announce_nuclear_programme(content, id),
            O::EndProgramme => self.end_nuclear_programme(content, id, false),
            O::CrossThreshold { test } => self.cross_nuclear_threshold(content, id, *test),
            O::Test => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Nuclear test", false);
                self.nuclear_test(content, id);
            }
            O::JoinAccord { accord } => self.join_nuclear_accord(content, id, *accord),
            O::LeaveAccord { accord } => {
                let mut s = self.nuclear_nation(id).standing(*accord);
                s.leaving = Some(later(day, ACCORD_NOTICE_DAYS));
                self.nun_mut(id).accords.insert(*accord, s);
                for o in &all {
                    if self.nuclear_nation(o).member(*accord) {
                        self.st_mut().shift_opinion(id, o, -6);
                        self.shift_trust(o, id, -8);
                    }
                }
                self.add_infamy(id, 6, "Leaving a nuclear treaty");
                self.shift_tension(5);
                self.world_news(
                    &[id],
                    &format!(
                        "{me} gives notice that it is leaving the {}.",
                        accord.label().to_lowercase()
                    ),
                );
            }
            O::StayInAccord { accord } => {
                let mut s = self.nuclear_nation(id).standing(*accord);
                s.leaving = None;
                self.nun_mut(id).accords.insert(*accord, s);
                for o in &all {
                    self.shift_trust(o, id, 2);
                }
                self.world_news(
                    &[id],
                    &format!(
                        "{me} will stay in the {} after all.",
                        accord.label().to_lowercase()
                    ),
                );
            }
            O::SetInspectors { admitted } => {
                self.nun_mut(id).policy.inspectors = *admitted;
                if *admitted {
                    self.inspect_nuclear_sites(content, id);
                } else {
                    self.refuse_inspectors(content, id, id);
                }
            }
            O::Renounce => self.begin_disarmament(content, id),
            O::Accuse { target } => self.expose_nuclear_programme(content, id, target),
            O::DemandInspectors { target } => {
                self.set_cooldown(id, target, 120);
                if target == &self.player {
                    self.add_nuclear_matter(NuclearMatterKind::Inspectors { from: id.clone() }, 20);
                } else if self.would_admit_inspectors(content, target, id) {
                    self.nun_mut(target).policy.inspectors = true;
                    self.inspect_nuclear_sites(content, target);
                } else {
                    self.refuse_inspectors(content, target, id);
                }
            }
            O::Bargain { target, bargain } => {
                self.set_cooldown(id, target, 120);
                if target == &self.player {
                    self.add_nuclear_matter(
                        NuclearMatterKind::Bargain {
                            from: id.clone(),
                            bargain: bargain.clone(),
                        },
                        30,
                    );
                } else if agreed {
                    self.strike_nuclear_bargain(content, id, target, bargain);
                } else {
                    self.event(
                        id,
                        false,
                        format!("{} turns the nuclear bargain down.", name(content, target)),
                    );
                }
            }
            O::OfferBargain { target, bargain } => {
                self.set_cooldown(id, target, 120);
                if agreed {
                    self.strike_nuclear_bargain(content, target, id, bargain);
                } else {
                    self.event(
                        id,
                        false,
                        format!("{} will not pay that price.", name(content, target)),
                    );
                }
            }
            O::Raid { target } => self.raid_nuclear_programme(content, id, target),
            O::Threaten { target, step } => self.climb_nuclear_ladder(content, id, target, *step),
            O::Defuse { target } => {
                if agreed {
                    self.defuse_nuclear_standoff(content, id, target);
                } else {
                    self.event(
                        id,
                        false,
                        format!("{} will not stand down.", name(content, target)),
                    );
                }
            }
            O::Prepare {
                target,
                strike,
                leg,
            } => {
                self.nun_mut(id).prepared = Some(PreparedLaunch {
                    target: target.clone(),
                    strike: *strike,
                    leg: *leg,
                    ordered: day,
                    ready: later(day, quote.days.unwrap_or(1)),
                    expires: later(day, 15),
                });
                self.set_nuclear_alert(content, id, NuclearAlert::Brink);
            }
            O::Launch => self.execute_prepared_launch(content, id),
            O::CancelLaunch => {
                self.nun_mut(id).prepared = None;
                self.shift_tension(-4);
                self.set_nuclear_alert(content, id, NuclearAlert::High);
                self.event(id, false, "The order is withdrawn.".to_string());
            }
            O::RecallBombers { flight } => {
                let target = self
                    .nu()
                    .flights
                    .iter()
                    .find(|f| f.id == *flight)
                    .map(|f| f.target.clone());
                self.nu_mut().flights.retain(|f| f.id != *flight);
                self.shift_tension(-5);
                self.add_infamy(id, 12, "Sent nuclear bombers and called them back");
                if let Some(t) = target {
                    self.world_news(
                        &[id, &t],
                        &format!(
                            "Nuclear bombers from {me} turn back before they reach {}.",
                            name(content, &t)
                        ),
                    );
                }
            }
            O::Answer { matter, choice } => {
                if let Some(m) = self.nu().matters.iter().find(|m| m.id == *matter).cloned() {
                    self.resolve_nuclear_matter(content, &m, *choice);
                }
            }
        }
        if self.nuclear_events_heard(id) == heard {
            self.event(id, false, order.done(content));
        }
        self.refresh_nuclear(content);
        Ok(())
    }
    fn nuclear_events_heard(&self, id: &CountryId) -> Option<u64> {
        self.event_sequences.as_ref()?.get(id).copied()
    }
    fn announce_nuclear_programme(&mut self, content: &Content, id: &CountryId) {
        let others: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        let Some(p) = self.nun_mut(id).programme.as_mut() else {
            return;
        };
        p.open = true;
        p.cover = false;
        for o in &others {
            p.known.insert(o.clone(), 100);
        }
        self.shift_approval(id, 4);
        self.note_offence(id, NuclearOffenceKind::Programme, 8, None);
        if self
            .nuclear_nation(id)
            .member(NuclearAccord::NonProliferation)
        {
            self.note_offence(id, NuclearOffenceKind::TreatyBreach, 9, None);
            self.add_infamy(id, 8, "A weapons programme against a signed promise");
        }
        if let Some(p) = self.nun_mut(id).programme.as_mut() {
            p.exposed = true;
        }
        for o in &others {
            self.st_mut().shift_opinion(id, o, -5);
        }
        self.shift_tension(8);
        let text = format!(
            "{} announces that it will build nuclear weapons.",
            name(content, id)
        );
        self.world_news(&[id], &text);
    }
}
fn lower(text: &str) -> String {
    text.to_lowercase()
}
fn span_days(days: u32) -> String {
    if days == 1 {
        "One day".into()
    } else {
        format!("{days} days")
    }
}
