//! Terms and execution of every military order. The quote decides; applying it only
//! carries out what the quote allowed.

use super::super::views::{money_text, name, target_name};
use super::*;

pub(super) const EXERCISE_STORES: i32 = 8;

pub(super) fn formations_on(command: &HighCommand, post: u64) -> usize {
    command
        .formations
        .iter()
        .filter(|f| f.post == Some(post))
        .count()
}
impl World {
    /// The front with one side's order replaced, as a forecast.
    pub(super) fn front_if(
        &self,
        content: &Content,
        war: &War,
        front: &Front,
        side: usize,
        order: Option<FrontOrder>,
    ) -> FrontReport {
        let mut imagined = front.clone();
        imagined.orders[side] = order;
        self.report_on(content, war, &imagined, false)
    }
    pub(super) fn war_side<'a>(
        &'a self,
        actor: &CountryId,
        war: u64,
    ) -> Result<(&'a War, usize), String> {
        let war = self.st().war(war).ok_or("That war is over.")?;
        let side = war.side(actor).ok_or("You are not fighting this war.")?;
        Ok((war, usize::from(!side)))
    }
    pub(super) fn own_holding<'a>(
        &'a self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> Result<&'a Holding, String> {
        self.th()
            .holdings
            .get(code)
            .filter(|h| &h.owner == actor)
            .ok_or_else(|| format!("You do not hold {}.", target_name(content, code)))
    }
    pub(super) fn refit_cost(&self, content: &Content, id: &CountryId, index: usize) -> i64 {
        let f = &self.command_of(id).formations[index];
        let strength = i64::from(self.formation_strengths(id)[index]);
        (self.force_unit_cost(content, id, f.kind.branch()) * strength / 5).max(1)
    }
    pub(in super::super) fn theatre_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &TheatreOrder,
    ) -> Result<Quote, String> {
        let state = self.st();
        let nation = self.nation(actor);
        let command = self.command_of(actor);
        let mut q = Quote::default();
        let formation = |id: u32| {
            command
                .formations
                .iter()
                .position(|f| f.id == id)
                .ok_or_else(|| "No such formation.".to_string())
        };
        match order {
            TheatreOrder::SetFrontOrder { front, order } => {
                let f = self.th().front(*front).ok_or("That front is closed.")?;
                let (war, side) = self.war_side(actor, f.war)?;
                if &f.sides[side] != actor && !war.leads(actor) {
                    return Err(format!(
                        "{} commands on this front.",
                        name(content, &f.sides[side])
                    ));
                }
                if f.orders[side] == *order {
                    return Err("Those are already the orders.".into());
                }
                if *order == Some(FrontOrder::AllOut) {
                    q.influence = 15;
                }
                let before = self.report_on(content, war, f, false).odds_for(side == 0);
                let after = self
                    .front_if(content, war, f, side, *order)
                    .odds_for(side == 0);
                q.lines.push(match order {
                    Some(o) => o.about().into(),
                    None => "The front follows the national stance.".into(),
                });
                q.lines.push(format!(
                    "Chance to win the next battle: {after}% (now {before}%)"
                ));
            }
            TheatreOrder::SetAxis { front, province } => {
                self.set_axis_terms(content, actor, *front, province.as_deref(), &mut q)?;
            }
            TheatreOrder::AssignFormation {
                formation: id,
                post,
            } => {
                let index = formation(*id)?;
                let f = &command.formations[index];
                let Some(post) = post else {
                    if !f.pinned {
                        return Err("The general staff already decides where it serves.".into());
                    }
                    q.lines
                        .push("The general staff sends it where it is needed".into());
                    return Ok(q);
                };
                if f.post == Some(*post) && f.pinned {
                    return Err("It is already there.".into());
                }
                let place = if let Some(front) = self.th().front(*post) {
                    self.war_side(actor, front.war)?;
                    front.name.clone()
                } else {
                    let c = self
                        .th()
                        .campaign(*post)
                        .filter(|c| &c.actor == actor)
                        .ok_or("You have no operation there.")?;
                    format!("the campaign in {}", target_name(content, &c.target))
                };
                q.lines.push(format!("{} moves to {place}", f.name));
                if let Some(old) = f.post.filter(|p| p != post)
                    && formations_on(command, old) == 1
                {
                    q.lines
                        .push("Nothing of yours stays behind where it leaves".into());
                }
                q.lines
                    .push("It stays there until you say otherwise".into());
            }
            TheatreOrder::Reorganise {
                formation: id,
                kind,
            } => {
                let index = formation(*id)?;
                let f = &command.formations[index];
                if !f.kind.siblings().contains(kind) {
                    return Err("A formation cannot change its branch.".into());
                }
                if f.kind == *kind {
                    return Err(format!("It already is: {}.", kind.label().to_lowercase()));
                }
                if let Some(until) = f.refit_until {
                    return Err(format!("Refitting until {}.", spelled(until)));
                }
                if f.post.is_some() {
                    return Err("It is in action. Bring it home first.".into());
                }
                q.influence = 5;
                q.cash = Money(self.refit_cost(content, actor, index));
                q.days = Some(REFIT_DAYS);
                q.lines = vec![
                    kind.about().into(),
                    format!("30% weaker for {REFIT_DAYS} days while it retrains"),
                ];
            }
            TheatreOrder::ReplaceCommander { formation: id } => {
                let f = &command.formations[formation(*id)?];
                let next = Commander::appoint(actor, command.officers + 1, 5);
                q.influence = 10;
                q.lines = vec![
                    format!("{} takes over from {}", next.name, f.commander.name),
                    format!("{}: {}", next.style.label(), next.style.about()),
                    format!(
                        "Experience {} instead of {}",
                        next.experience, f.commander.experience
                    ),
                ];
            }
            TheatreOrder::Exercise => {
                if state.wars_of(actor).next().is_some() {
                    return Err("The forces are at war, not on exercise.".into());
                }
                if let Some(last) = command.exercised {
                    let next = CampaignDay::new(last.units() + EXERCISE_DAYS);
                    if next > self.day {
                        return Err(format!(
                            "The next exercise can be held from {}.",
                            spelled(next)
                        ));
                    }
                }
                if command.equipment < 20 || command.fuel < 20 {
                    return Err("Stores are too low: equipment and fuel must reach 20.".into());
                }
                q.influence = 5;
                q.cash = Money(self.bps(content, actor, 2).max(1));
                q.lines = vec![
                    "+25 organisation and +4 experience for every formation".into(),
                    format!("Uses {EXERCISE_STORES} equipment and fuel"),
                    "Governments that dislike you like you a little less".into(),
                ];
            }
            TheatreOrder::SetProduction { level } => {
                if command.production == *level {
                    return Err("That is already the policy.".into());
                }
                let fighting = state.wars_of(actor).next().is_some();
                if *level == Production::Total
                    && !fighting
                    && nation.mobilisation == Mobilisation::Peacetime
                {
                    return Err("A war economy needs a war, or mobilisation.".into());
                }
                q.influence = 5;
                let (cost, mood) = level.burden();
                q.lines
                    .push(format!("+{} equipment and fuel a week", level.weekly()));
                if cost != 0 {
                    let money = self.gdp(content, actor) * i64::from(cost.abs()) / 10_000;
                    q.lines.push(format!(
                        "{} {} a year",
                        if cost > 0 { "Costs" } else { "Saves" },
                        money_text(money)
                    ));
                }
                if mood != 0 {
                    q.lines.push(format!("{mood} public mood while it lasts"));
                }
            }
            TheatreOrder::StudyDoctrine { path } => {
                if let Some(course) = &command.course {
                    return Err(format!(
                        "The staff college is busy until {}.",
                        spelled(course.ready)
                    ));
                }
                let switching = command.doctrine.is_some_and(|d| d != *path);
                let step = if switching { 0 } else { command.steps };
                if step >= 4 {
                    return Err("This school of thought is complete.".into());
                }
                let (influence, days) = DOCTRINE_COST[step as usize];
                q.influence = influence + if switching { DOCTRINE_SWITCH } else { 0 };
                q.days = Some(days);
                q.lines = vec![
                    format!("{}: {}", path.steps()[step as usize], path.step_text()),
                    path.about().into(),
                ];
                if switching {
                    q.lines.push(format!(
                        "All {} steps of {} are lost when it completes",
                        command.steps,
                        command.doctrine.expect("doctrine").label()
                    ));
                }
            }
            TheatreOrder::Blockade { war, impose } => {
                let (w, side) = self.war_side(actor, *war)?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerent can order a blockade.".into());
                }
                let room = self.th().rooms.get(war).ok_or("Fighting has not begun.")?;
                if room.blockade[side] == *impose {
                    return Err(if *impose {
                        "The blockade is already in place.".into()
                    } else {
                        "There is no blockade to lift.".into()
                    });
                }
                let foe = if side == 0 { &w.defender } else { &w.attacker };
                let enemy = name(content, foe);
                if *impose {
                    if !province_has_coast(&foe.0) {
                        return Err(format!("{enemy} has no coast to blockade."));
                    }
                    let control = if side == 0 {
                        room.sea_control
                    } else {
                        -room.sea_control
                    };
                    if control < BLOCKADE_CONTROL {
                        return Err(format!(
                            "Needs command of the sea: {BLOCKADE_CONTROL}, you have {control}."
                        ));
                    }
                    q.influence = 15;
                    q.lines = vec![
                        format!(
                            "{enemy} loses {}% of GDP a year and 40% of deliveries",
                            // Tenths, from basis points.
                            format_args!("{}.{}", (20 + control) / 100, (20 + control) % 100 / 10)
                        ),
                        "Weaker enemy supply on every front, faster exhaustion".into(),
                        "+3 world tension. Breaks if you lose command of the sea".into(),
                    ];
                } else {
                    q.lines.push(format!("Ships reach {enemy} again"));
                }
            }
            TheatreOrder::BuildCase { target } => {
                let major = CountryId(target.clone());
                let place = target_name(content, target);
                if &major == actor {
                    return Err("Choose another government.".into());
                }
                if state.nations.contains_key(&major) {
                    if state.has_pact(actor, &major, Pact::Alliance) {
                        return Err(format!("{place} is your ally."));
                    }
                    if state.at_war(actor, &major) {
                        return Err(format!("You are already at war with {place}."));
                    }
                } else if state.minors.contains_key(target) {
                    self.occupied_refusal(content, target)?;
                } else {
                    return Err("Unknown target.".into());
                }
                let mine = || self.th().cases.iter().filter(|c| &c.actor == actor);
                if let Some(case) = mine().find(|c| &c.target == target) {
                    return Err(if case.ready > self.day {
                        format!("The case will be ready on {}.", spelled(case.ready))
                    } else {
                        format!("Your case holds until {}.", spelled(case.expires))
                    });
                }
                if mine().count() >= 2 {
                    return Err("Two cases at a time are enough for any ministry.".into());
                }
                q.influence = 20;
                q.days = Some(CASE_DAYS);
                let now = self.pretext_total(content, actor, target);
                let need = if state.nations.contains_key(&major) {
                    JUSTIFIED_WAR
                } else {
                    JUSTIFIED_CAMPAIGN
                };
                q.lines = vec![
                    format!("Pretext rises from {now} to {} of {need}", now + CASE_VALUE),
                    "A justified war costs less influence and far less goodwill".into(),
                    format!("{place} and the world will notice: +1 tension"),
                ];
            }
            TheatreOrder::Invade { target } => {
                self.invasion_terms(content, actor, target, &mut q)?
            }
            TheatreOrder::SetCampaignPace { campaign, pace } => {
                let c = self
                    .th()
                    .campaign(*campaign)
                    .filter(|c| &c.actor == actor)
                    .ok_or("That campaign is over.")?;
                if c.pace == *pace {
                    return Err("That is already the pace.".into());
                }
                q.lines.push(pace.about().into());
            }
            TheatreOrder::Withdraw { campaign } => {
                let c = self
                    .th()
                    .campaign(*campaign)
                    .filter(|c| &c.actor == actor)
                    .ok_or("That campaign is over.")?;
                q.lines = vec![
                    format!("{} stays free", target_name(content, &c.target)),
                    "−6 prestige; all influence there is lost".into(),
                ];
            }
            TheatreOrder::SetGarrison { state: code, level } => {
                let h = self.own_holding(content, actor, code)?;
                if h.garrison == *level {
                    return Err("That is already the garrison.".into());
                }
                let (now, next) = (h.garrison_points(), level.points(h.weight));
                let spare = nation.army - self.garrison_points(actor);
                if next - now > spare.max(0) {
                    return Err(format!(
                        "Needs {} army strength; {} is free.",
                        next - now,
                        spare.max(0)
                    ));
                }
                q.lines = vec![
                    format!("Ties down {next} army strength (now {now})"),
                    match level {
                        Garrison::Light => "Cheap, but resistance grows".into(),
                        Garrison::Standard => "Keeps most of the country quiet".into(),
                        Garrison::Heavy => "Presses resistance down hard".into(),
                    },
                ];
            }
            TheatreOrder::Integrate { state: code, on } => {
                let h = self.own_holding(content, actor, code)?;
                if h.annexed {
                    return Err("It is already part of the country.".into());
                }
                if h.integrating == *on {
                    return Err("That is already the policy.".into());
                }
                if *on {
                    if h.resistance > INTEGRATION_RESISTANCE {
                        return Err(format!(
                            "Resistance must fall to {INTEGRATION_RESISTANCE}; it is {}.",
                            h.resistance
                        ));
                    }
                    q.influence = 10;
                    q.lines = vec![
                        "Progress every month while resistance is low".into(),
                        "At 100 the state can be annexed".into(),
                        "Higher occupation costs and some more resistance".into(),
                    ];
                } else {
                    q.lines.push("Progress so far is kept".into());
                }
            }
            TheatreOrder::Release { state: code } => {
                let h = self.own_holding(content, actor, code)?;
                q.lines = vec![
                    format!("{} governs itself again", target_name(content, code)),
                    format!("{} army strength comes home", h.garrison_points()),
                    "+4 prestige and a better opinion everywhere".into(),
                ];
            }
            TheatreOrder::MakeProtectorate { state: code } => {
                let h = self.own_holding(content, actor, code)?;
                if h.annexed {
                    return Err("It is annexed. Release it instead.".into());
                }
                let from = CampaignDay::new(h.since.units() + PROTECTORATE_DAYS);
                if from > self.day {
                    return Err(format!(
                        "A loyal government needs time: until {}.",
                        spelled(from)
                    ));
                }
                if h.resistance > PROTECTORATE_RESISTANCE {
                    return Err(format!(
                        "Resistance must fall to {PROTECTORATE_RESISTANCE}; it is {}.",
                        h.resistance
                    ));
                }
                q.influence = 25;
                q.lines = vec![
                    "It joins your sphere at 75% under a friendly government".into(),
                    "Your garrison comes home; rivals can court it again".into(),
                ];
            }
            TheatreOrder::Annex { state: code } => {
                let h = self.own_holding(content, actor, code)?;
                if h.annexed {
                    return Err("It is already annexed.".into());
                }
                if h.integration < 100 {
                    return Err(format!(
                        "Integration must reach 100; it is {}.",
                        h.integration
                    ));
                }
                q.influence = 100;
                q.lines = vec![
                    "Permanent: its economy counts as yours".into(),
                    format!(
                        "{} infamy: nearly every government objects",
                        annexation_infamy(h.weight)
                    ),
                    "Resistance never quite ends; a garrison stays".into(),
                ];
                q.lines
                    .extend(self.alarm_line(content, actor, code, annexation_alarm(h.weight)));
            }
            TheatreOrder::OfferSettlement {
                war,
                demands,
                concessions,
            } => {
                let (w, side) = self.war_side(actor, *war)?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerents can negotiate.".into());
                }
                let other = if side == 0 { &w.defender } else { &w.attacker };
                let them = name(content, other);
                if let Some(until) = state
                    .relation(actor, other)
                    .and_then(|r| r.cooldown_until)
                    .filter(|d| *d > self.day)
                {
                    return Err(format!("{them} is not talking until {}.", spelled(until)));
                }
                if other == &self.player && self.th().offers.iter().any(|o| o.war == *war) {
                    return Err("Terms are already on the table.".into());
                }
                self.settlement_legal(content, actor, other, demands, concessions)?;
                for d in demands {
                    q.lines.push(format!(
                        "You gain: {}",
                        self.demand_name(content, d).to_lowercase()
                    ));
                }
                for d in concessions {
                    q.lines.push(format!(
                        "You give: {}",
                        self.demand_name(content, d).to_lowercase()
                    ));
                }
                if q.lines.is_empty() {
                    q.lines
                        .push("The war ends with no gains on either side".into());
                }
                q.lines
                    .push(format!("A {}-year truce follows", TRUCE_DAYS / 365));
                let unpaid: Vec<String> = w
                    .partners_of(actor)
                    .filter(|p| {
                        !demands
                            .iter()
                            .any(|d| matches!(d, Demand::Spoils { country } if country == *p))
                    })
                    .map(|p| name(content, p))
                    .collect();
                if !unpaid.is_empty()
                    && demands
                        .iter()
                        .map(|d| self.demand_price(content, d))
                        .sum::<i32>()
                        >= 45
                {
                    q.lines.push(format!(
                        "{} fought beside you and would get nothing",
                        and_list(&unpaid)
                    ));
                }
                if other != &self.player {
                    let answer =
                        self.settlement_acceptance(content, w, actor, demands, concessions);
                    q.lines.push(if answer.accepted() {
                        format!("{them} would sign")
                    } else if self
                        .counter_offer(content, w, actor, demands, concessions)
                        .is_some()
                    {
                        format!("{them} would refuse, with a counter-offer")
                    } else {
                        format!("{them} would refuse and close talks for 30 days")
                    });
                    q.acceptance = Some(answer);
                }
            }
            TheatreOrder::AnswerSettlement { offer, accept } => {
                let o = self
                    .th()
                    .offers
                    .iter()
                    .find(|o| o.id == *offer)
                    .filter(|_| actor == &self.player)
                    .ok_or("That offer has lapsed.")?;
                if *accept && o.kind != SettlementKind::Peace {
                    q.lines = if o.kind == SettlementKind::Ceasefire {
                        vec![
                            format!("The guns fall silent for {CEASEFIRE_DAYS} days"),
                            "Talks are easier meanwhile, and both armies recover".into(),
                        ]
                    } else if state.war(o.war).is_some_and(|w| w.leads(actor)) {
                        vec![format!(
                            "{} leaves the war; the others fight on",
                            name(content, &o.from)
                        )]
                    } else {
                        vec![
                            "You leave the war; a truce follows".into(),
                            "Your partner fights on alone: −20 opinion, −20 trust".into(),
                        ]
                    };
                } else if *accept {
                    for d in &o.concessions {
                        q.lines.push(format!(
                            "You gain: {}",
                            self.demand_name(content, d).to_lowercase()
                        ));
                    }
                    for d in &o.demands {
                        q.lines.push(format!(
                            "You give: {}",
                            self.demand_name(content, d).to_lowercase()
                        ));
                    }
                    q.lines.push("The war ends today".into());
                } else {
                    q.lines.push("The war goes on; no talks for 30 days".into());
                }
            }
            TheatreOrder::ProposeCeasefire { war } => {
                self.ceasefire_terms(content, actor, *war, &mut q)?;
            }
            TheatreOrder::BreakCeasefire { war } => {
                let (w, _) = self.war_side(actor, *war)?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerents decide this.".into());
                }
                self.ceasefire(*war).ok_or("There is no ceasefire.")?;
                q.lines = vec![
                    "Fighting starts again today on every front".into(),
                    "+6 infamy; the world's trust in you falls by 5".into(),
                    format!(
                        "{} gains strong grounds for war",
                        name(content, w.opponent(actor))
                    ),
                ];
            }
            TheatreOrder::SeparatePeace { war, with } => {
                self.separate_terms(content, actor, *war, with, &mut q)?;
            }
            TheatreOrder::BreakClause { clause } => {
                self.break_terms(content, actor, *clause, &mut q)?;
            }
            TheatreOrder::SignPeace { with } => {
                self.final_peace_terms(content, actor, with, &mut q)?;
            }
            TheatreOrder::AnswerClash { clash, answer } => {
                self.clash_terms(content, actor, *clash, *answer, &mut q)?;
            }
            TheatreOrder::Strike { target, kind } => {
                self.strike_terms(content, actor, target, *kind, &mut q)?;
            }
            TheatreOrder::GuaranteeState { state: code } => {
                self.guarantee_legal(content, actor, code)?;
                q.influence = 15;
                q.lines = vec![
                    format!(
                        "For {} years you promise to answer an attack on {}",
                        GUARANTEE_DAYS / 365,
                        target_name(content, code)
                    ),
                    "Whoever invades it gives you strong grounds for war".into(),
                    if self.is_dual(code) {
                        "If it is attacked, it calls you to its side".into()
                    } else {
                        "Invaders meet 25% stronger resistance, and most think twice".into()
                    },
                ];
            }
            TheatreOrder::Defy { war } => {
                self.guns_silent(*war)?;
                let (w, side) = self.war_side(actor, *war)?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerents decide this.".into());
                }
                let room = self.th().rooms.get(war).ok_or("Fighting has not begun.")?;
                if room.ladder < 3 {
                    return Err("There is no standoff to defy: the ladder is below Alert.".into());
                }
                if room.defiant[side] {
                    return Err("You have already refused to stop.".into());
                }
                q.influence = 40;
                q.lines = vec![
                    "The war no longer ends by itself at war score 60".into(),
                    format!(
                        "Above 60 you stand at the brink: {NUCLEAR_BRINK_DAYS} days to make peace"
                    ),
                    "After that both countries are ruined and nobody wins".into(),
                    "−10 prestige, +10 world tension".into(),
                ];
            }
            TheatreOrder::StandDown { war } => {
                let (w, side) = self.war_side(actor, *war)?;
                let room = self.th().rooms.get(war).ok_or("Fighting has not begun.")?;
                if !w.leads(actor) || !room.defiant[side] {
                    return Err("You have not raised the stakes.".into());
                }
                q.lines = vec![
                    "Deterrence works again: above 60 the war ends in a standoff".into(),
                    "−4 prestige, −5 world tension".into(),
                ];
            }
        }
        Ok(q)
    }
    pub(super) fn invasion_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &str,
        q: &mut Quote,
    ) -> Result<(), String> {
        let state = self.st();
        let nation = self.nation(actor);
        let minor = state.minors.get(target).ok_or("Unknown regional state.")?;
        let place = target_name(content, target);
        self.occupied_refusal(content, target)?;
        self.full_nation_refusal(content, target, "Declare war on it instead.")?;
        if self.nuclear_smaller_state(target).is_some() {
            return Err(format!("{place} has nuclear weapons; nobody would dare."));
        }
        if let Some(overlord) = &nation.overlord {
            return Err(format!(
                "{} decides your foreign wars.",
                name(content, overlord)
            ));
        }
        if minor.sphere.as_ref() == Some(actor) {
            return Err(format!("{place} already follows you."));
        }
        if let Some(patron) = &minor.sphere
            && (state.has_pact(actor, patron, Pact::Alliance)
                || state.nations[patron].overlord.as_ref() == Some(actor))
        {
            return Err(format!(
                "{place} belongs to your ally {}.",
                name(content, patron)
            ));
        }
        if nation.disarmed_until.is_some_and(|d| d > self.day) {
            return Err("Disarmament terms forbid it.".into());
        }
        if nation.exhaustion >= 50 {
            return Err("The country is too exhausted for another war.".into());
        }
        if self.th().campaigns.iter().any(|c| &c.actor == actor) {
            return Err("One campaign at a time.".into());
        }
        let forecast = self
            .campaign_forecast(content, actor, target)
            .ok_or("Unknown regional state.")?;
        let command = self.command_of(actor);
        let strengths = self.formation_strengths(actor);
        let sent = |branch: Branch| -> i32 {
            command
                .formations
                .iter()
                .zip(&strengths)
                .filter(|(f, _)| forecast.formations.contains(&f.id) && f.kind.branch() == branch)
                .map(|(_, p)| *p)
                .sum()
        };
        if sent(Branch::Army) == 0 {
            return Err(
                "Every army formation is at a front or retraining. Finish that first.".into(),
            );
        }
        if !by_land(actor, target) && sent(Branch::Navy) == 0 {
            return Err("It lies across the sea and no fleet is free to carry the army.".into());
        }
        q.influence = if forecast.justified { 35 } else { 70 };
        q.lines.push(format!(
            "Strength {} against {}: {}",
            forecast.force,
            forecast.garrison,
            match forecast.weeks {
                Some(w) => format!("about {w} weeks"),
                None => "likely to fail".into(),
            }
        ));
        q.lines.push(if forecast.justified {
            "Your reasons will convince some".into()
        } else {
            format!("No convincing reason: {JUSTIFIED_CAMPAIGN} pretext is needed")
        });
        q.lines.push(format!(
            "{} infamy; prestige, opinion and tension suffer",
            forecast.infamy
        ));
        let weight = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(target))
            .map_or(1, |m| m.weight);
        let shock = invasion_alarm(weight, forecast.justified);
        q.lines
            .extend(self.alarm_line(content, actor, target, shock));
        for g in self.guarantor_of(target).filter(|g| &g.guarantor != actor) {
            q.lines.push(format!(
                "{} has guaranteed {place} and gains strong grounds for war",
                name(content, &g.guarantor)
            ));
        }
        if let Some((who, title)) = self.org_guardian(target, actor) {
            q.lines.insert(
                0,
                format!(
                    "This means war with {}: {place} is in the {title}",
                    name(content, &who)
                ),
            );
        }
        q.lines.push(format!(
            "Afterwards: {} garrison strength, resistance near {}%",
            forecast.garrisons[1], forecast.resistance[1]
        ));
        if let Some(patron) = &minor.sphere {
            q.lines.push(format!(
                "{} arms the defence and gains a reason for war",
                name(content, patron)
            ));
        }
        Ok(())
    }
}
