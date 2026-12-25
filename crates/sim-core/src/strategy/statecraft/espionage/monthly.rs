//! Orders, the passing of time, and services the player does not control.
use super::super::ai::order;
use super::*;
use IntelligenceOrder as I;

fn intel(o: IntelligenceOrder) -> StrategyAction {
    order(StatecraftOrder::Intelligence(o))
}
/// Random matters come to the player's desk no more often than this.
const DILEMMA_REST: u32 = 150;

impl World {
    pub(in crate::strategy::statecraft) fn espionage_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &IntelligenceOrder,
    ) -> Result<Quote, String> {
        match order {
            I::SetBudget { .. }
            | I::SetFocus { .. }
            | I::SetPowers { .. }
            | I::ReplaceChief { .. }
            | I::Protect { .. } => self.service_terms(actor, order),
            I::HireOfficer
            | I::PostOfficer { .. }
            | I::RecallOfficer { .. }
            | I::SwapOfficers { .. }
            | I::BuyBack { .. }
            | I::TurnOfficer { .. }
            | I::ReleaseOfficer { .. } => self.officer_terms(content, actor, order),
            I::Investigate | I::Sweep => self.home_terms(content, actor, order),
            I::Plan {
                target,
                operation,
                approach,
            } => self.plan_terms(content, actor, target, *operation, *approach),
            I::Abort { target } => {
                let them = self.other_power(content, actor, target)?;
                if !self
                    .sc()
                    .operations
                    .iter()
                    .any(|o| &o.owner == actor && &o.target == target)
                {
                    return Err(format!("Nothing is under way in {them}."));
                }
                Ok(Quote {
                    lines: vec![
                        "The operation ends here; what it cost is lost".into(),
                        "The network loses 4 strength".into(),
                    ],
                    ..Default::default()
                })
            }
            I::Settle { dilemma, option } => self.dilemma_terms(content, actor, *dilemma, *option),
        }
    }
    pub(in crate::strategy::statecraft) fn apply_espionage(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &IntelligenceOrder,
        quote: &Quote,
    ) {
        match order {
            I::SetBudget { level } => {
                self.service_mut(id).budget = *level;
                self.event(
                    id,
                    false,
                    format!(
                        "The budget of the secret service is now {}.",
                        BUDGET_LABELS[(*level).clamp(0, MAX_BUDGET) as usize].to_lowercase()
                    ),
                );
            }
            I::SetFocus { branch } => {
                self.service_mut(id).focus = *branch;
                self.event(
                    id,
                    false,
                    format!(
                        "The secret service puts {} first.",
                        branch.label().to_lowercase()
                    ),
                );
            }
            I::SetPowers { powers } => {
                self.service_mut(id).powers = *powers;
                self.event(
                    id,
                    false,
                    format!(
                        "The powers of the secret service are now {}.",
                        powers.label().to_lowercase()
                    ),
                );
            }
            I::ReplaceChief { quality } => {
                let c = self
                    .chief_candidates(id)
                    .into_iter()
                    .find(|c| c.quality == *quality);
                if let Some(c) = c {
                    self.install_chief(content, id, c);
                }
            }
            I::Protect { programme } => {
                self.service_mut(id).protected = *programme;
                let text = match programme {
                    Some(p) => format!("Guards are posted: {}.", p.label().to_lowercase()),
                    None => "The guards are sent home.".into(),
                };
                self.event(id, false, text);
            }
            I::HireOfficer
            | I::PostOfficer { .. }
            | I::RecallOfficer { .. }
            | I::SwapOfficers { .. }
            | I::BuyBack { .. }
            | I::TurnOfficer { .. }
            | I::ReleaseOfficer { .. } => self.apply_officer(content, id, order, quote),
            I::Investigate => {
                let ready = self.in_days(quote.days.unwrap_or(INQUIRY_DAYS));
                self.service_mut(id).inquiry = Some(ready);
                self.event(id, false, "A small team begins to read old travel records.");
            }
            I::Sweep => self.sweep(content, id),
            I::Plan {
                target,
                operation,
                approach,
            } => self.apply_plan(content, id, target, *operation, *approach, quote),
            I::Abort { target } => {
                self.sc_mut()
                    .operations
                    .retain(|o| !(&o.owner == id && &o.target == target));
                self.shift_network(id, target, -4);
                self.event(
                    id,
                    false,
                    format!("The operation in {} is called off.", name(content, target)),
                );
            }
            I::Settle { dilemma, option } => self.settle_dilemma(content, *dilemma, *option),
        }
    }

    // ---- Every day -----------------------------------------------------------

    pub(in crate::strategy::statecraft) fn espionage_daily(&mut self, content: &Content) {
        // One day ahead, so that nothing on file is ever overdue.
        let day = self.day;
        let late = |d: &CampaignDay| d.units() <= day.units() + 1;
        self.esp_mut().assets.retain(|a| !late(&a.until));
        self.esp_mut().cases.retain(|c| !late(&c.until));
        let overdue: Vec<(u64, usize)> = self
            .esp()
            .dilemmas
            .iter()
            .filter(|d| late(&d.expires))
            .map(|d| (d.id, d.answers().len() - 1))
            .collect();
        for (id, last) in overdue {
            self.settle_dilemma(content, id, last);
        }
        let due: Vec<CountryId> = self
            .esp()
            .services
            .iter()
            .filter(|(_, s)| s.inquiry.as_ref().is_some_and(late))
            .map(|(c, _)| c.clone())
            .collect();
        for id in due {
            self.service_mut(&id).inquiry = None;
            self.finish_inquiry(content, &id);
        }
        self.complicate(content);
    }
    /// Settle every open case file now, as if its last day had come.
    pub(in crate::strategy) fn clear_intelligence_desk(&mut self, content: &Content) {
        let open: Vec<(u64, usize)> = (self.esp().dilemmas.iter())
            .map(|d| (d.id, d.answers().len() - 1))
            .collect();
        for (id, last) in open {
            self.settle_dilemma(content, id, last);
        }
    }
    /// Halfway through, something changes for about half of the player's plans.
    fn complicate(&mut self, content: &Content) {
        let me = self.player.clone();
        let today = self.day.units();
        let halfway: Option<CountryId> = self
            .sc()
            .operations
            .iter()
            .find(|o| {
                o.owner == me
                    && o.started.units()
                        + (o.ready.units().saturating_sub(o.started.units())) / 2
                        == today
                    && !self.esp().dilemmas.iter().any(|d| {
                        matches!(&d.kind, DilemmaKind::Complication { target, .. } if target == &o.target)
                    })
            })
            .filter(|o| o.ready.units() > today + DILEMMA_DAYS / 2)
            .map(|o| o.target.clone());
        if let Some(target) = halfway
            && self.roll(&format!("complication:{}", target.0), 100) < 55
        {
            let pick = self.roll(
                &format!("turn:{}", target.0),
                Complication::ALL.len() as i32,
            );
            let turn = Complication::ALL[pick as usize];
            self.open_dilemma(content, DilemmaKind::Complication { target, turn });
        }
    }
    fn finish_inquiry(&mut self, content: &Content, id: &CountryId) {
        let found = self.leak(id).is_some()
            && self.roll(&format!("inquiry:{}", id.0), 100) < self.inquiry_chance(id);
        let wrong = !found
            && self.roll(&format!("inquiry-wrong:{}", id.0), 100)
                < 45 - (self.branch_level(id, ServiceBranch::CounterIntelligence) - 45) / 2;
        if id != &self.player {
            if found {
                let open = self.roll(&format!("inquiry-open:{}", id.0), 100) < 40;
                self.plug_leak(content, id, open);
            }
            return;
        }
        if !found && !wrong {
            self.event(id, false, "The investigation ends without a name.");
            return;
        }
        let noise = self.roll("inquiry-evidence", 36);
        let key = format!("{}:suspect:{}", self.seed, self.day.units());
        self.open_dilemma(
            content,
            DilemmaKind::Suspect {
                name: invented_name(&id.0, &key),
                guilty: found,
                evidence: if found { 55 + noise } else { 30 + noise },
            },
        );
    }

    // ---- Every month ---------------------------------------------------------

    pub(in crate::strategy::statecraft) fn espionage_monthly(
        &mut self,
        content: &Content,
        ids: &[CountryId],
    ) {
        for id in ids {
            if self.service(id).is_none() {
                continue;
            }
            self.train_service(content, id);
            self.watch_chief(content, id);
            self.review_abuse(content, id);
            self.watch_barracks(id);
            self.watch_leaks(content, id);
        }
        self.keep_officers(content);
        self.review_cases(content);
        self.partners_leak(content);
        self.gather_intelligence(content);
        self.walk_in(content);
    }
    /// Branches move a point at a time towards what money and attention allow.
    fn train_service(&mut self, content: &Content, id: &CountryId) {
        for (i, b) in ServiceBranch::ALL.iter().enumerate() {
            let target: i32 = self
                .branch_target(content, id, *b)
                .iter()
                .map(|p| p.1)
                .sum::<i32>()
                .clamp(5, 95);
            let first = self.service(id).is_some_and(|s| s.focus == *b);
            let quick = if first { 70 } else { 40 };
            if self.roll(&format!("train:{}:{i}", id.0), 100) < quick {
                let level = &mut self.service_mut(id).levels[i];
                *level += (target - *level).signum();
            }
        }
    }
    fn watch_chief(&mut self, content: &Content, id: &CountryId) {
        let Some(s) = self.service(id).cloned() else {
            return;
        };
        let served = self.day.units().saturating_sub(s.chief.since.units()) / 360;
        // Chiefs retire after some years in the chair.
        if served >= 4 && self.roll(&format!("retire:{}", id.0), 100) < served as i32 - 2 {
            if let Some(c) = self.chief_candidates(id).into_iter().next() {
                let text = format!("{} retires as head of the secret service.", s.chief.name);
                self.event(id, false, text);
                self.install_chief(content, id, c);
            }
            return;
        }
        let wear = match s.chief.quality {
            ChiefTrait::Loyalist => 0,
            ChiefTrait::Schemer => 60,
            _ => 30,
        } - 10 * (s.budget - 1);
        if self.roll(&format!("loyalty:{}", id.0), 100) < wear {
            let c = &mut self.service_mut(id).chief;
            c.loyalty = (c.loyalty - 1).max(0);
        }
        if s.chief.loyalty < 40 && self.roll(&format!("schemes:{}", id.0), 100) < 8 {
            if id == &self.player {
                self.desk_matter(content, DilemmaKind::ProudChief);
            } else {
                self.chief_schemes(content, id);
            }
        }
    }
    /// A matter that can wait until the player's desk is clear.
    fn desk_matter(&mut self, content: &Content, kind: DilemmaKind) {
        let rested = self
            .esp()
            .last_dilemma
            .is_none_or(|d| d.units() + DILEMMA_REST <= self.day.units());
        if rested && self.esp().dilemmas.is_empty() {
            self.open_dilemma(content, kind);
        }
    }
    /// What the service does at home comes out in the newspapers, or in the queue
    /// outside the bakery.
    fn review_abuse(&mut self, content: &Content, id: &CountryId) {
        let open = self.is_competitive(content, id);
        let s = self.service_mut(id);
        let hunter = i32::from(s.chief.quality == ChiefTrait::Hunter);
        s.abuse += match s.powers {
            ServicePowers::Narrow => -2,
            ServicePowers::Usual => hunter - 1,
            ServicePowers::Wide => 2 + hunter,
        };
        s.abuse = s.abuse.clamp(0, 100);
        let abuse = s.abuse;
        if abuse < 20 || self.roll(&format!("abuse:{}", id.0), 100) >= abuse / 6 {
            return;
        }
        if open {
            if id == &self.player {
                self.desk_matter(content, DilemmaKind::Scandal);
            } else {
                self.shift_approval(id, -2);
                self.service_mut(id).abuse = abuse / 2;
                self.event(
                    id,
                    false,
                    "A scandal about private letters shakes the secret service.",
                );
            }
        } else {
            if let Some(p) = self.st_mut().politics.countries.get_mut(id) {
                p.unrest = (p.unrest + 4).min(100);
            }
            self.service_mut(id).abuse = abuse / 2;
            self.event(
                id,
                false,
                "A prisoner dies in the cellars of the secret police. The funeral becomes a march.",
            );
        }
    }
    /// With wide powers the service finds plotters before they find their nerve.
    fn watch_barracks(&mut self, id: &CountryId) {
        let wide = self
            .service(id)
            .is_some_and(|s| s.powers == ServicePowers::Wide && s.chief.loyalty >= 40);
        let plotting = self
            .politics_of(id)
            .is_some_and(|p| p.plot_since.is_some() && p.upheaval.is_none());
        if wide
            && plotting
            && self.roll(&format!("barracks:{}", id.0), 100)
                < self.branch_level(id, ServiceBranch::CounterIntelligence) / 2
        {
            if let Some(p) = self.st_mut().politics.countries.get_mut(id) {
                p.plot_since = None;
                p.loyalty = (p.loyalty + 8).min(100);
                let g = p.group_mut(GroupKind::Security);
                g.mood = (g.mood + 6).min(100);
            }
            let own = id == &self.player;
            self.event(
                id,
                own,
                "The service arrests a circle of officers who met too often.",
            );
        }
    }
    /// Listening posts and insiders do not stay hidden for ever.
    fn watch_leaks(&mut self, content: &Content, id: &CountryId) {
        let watch = self.counter_intelligence(id);
        let hunters = self.branch_level(id, ServiceBranch::CounterIntelligence);
        let taps: Vec<CountryId> = self
            .esp()
            .assets
            .iter()
            .filter(|a| a.kind == AssetKind::Tap && &a.target == id)
            .map(|a| a.owner.clone())
            .collect();
        for by in taps {
            if self.roll(&format!("tap:{}:{}", by.0, id.0), 100) < 1 + watch + (hunters - 45) / 15 {
                self.drop_asset(AssetKind::Tap, &by, id);
                self.shift_trust(id, &by, -5);
                self.incident(&by, id, "A listening post found", -5);
                let (me, them) = (name(content, id), name(content, &by));
                self.event(
                    id,
                    false,
                    format!("A listening post of {them} is found and closed."),
                );
                self.event(&by, false, format!("{me} finds your listening post."));
            }
        }
        // Governments left to themselves look into it now and then.
        if id != &self.player
            && self.leak(id).is_some()
            && self.ai_chance(id, "inquiry", 3 + 2 * watch)
        {
            self.ai_order(content, id, intel(I::Investigate));
        }
    }
    /// Officers whose post has gone come home; nobody stays in a cell for ever.
    fn keep_officers(&mut self, content: &Content) {
        let day = self.day.units();
        for o in self.esp().officers.clone() {
            if let Some(place) = &o.posting {
                let exposed =
                    o.cover == Cover::Diplomat && self.ties(&o.owner, place) < Ties::Charge;
                if self.network(&o.owner, place).is_none() || exposed {
                    if let Some(x) = self.officer_mut(o.id) {
                        x.posting = None;
                    }
                    self.event(&o.owner, false, format!("{} comes home.", o.name));
                }
            }
            if let (Some(holder), Some(since)) = (&o.held_by, o.held_since)
                && day.saturating_sub(since.units()) >= PRISON_DAYS
            {
                self.free_officer(o.id);
                let them = name(content, holder);
                self.event(&o.owner, false, format!("{them} lets {} go home.", o.name));
            }
        }
    }
    /// What is shared can be lost by the friend it was shared with.
    fn partners_leak(&mut self, content: &Content) {
        let assets: Vec<(CountryId, CountryId)> = self
            .esp()
            .assets
            .iter()
            .filter(|a| a.kind == AssetKind::Insider)
            .map(|a| (a.owner.clone(), a.target.clone()))
            .collect();
        for (spy, friend) in assets {
            for source in self.intelligence_partners(&friend) {
                if source == spy
                    || self.network(&source, &spy).is_none()
                    || self.roll(&format!("friend:{}:{}:{}", spy.0, friend.0, source.0), 100) >= 3
                {
                    continue;
                }
                self.shift_network(&source, &spy, -15);
                let (a, b) = (name(content, &friend), name(content, &spy));
                let own = source == self.player;
                self.event(
                    &source,
                    own,
                    format!("Names you shared with {a} have reached {b}: −15 strength for your network there."),
                );
            }
        }
    }
    fn walk_in(&mut self, content: &Content) {
        let me = self.player.clone();
        if self.roll("walk-in", 100) >= 6 {
            return;
        }
        let list: Vec<CountryId> = self
            .others(&me)
            .into_iter()
            .filter(|c| self.network(&me, c).is_some() && self.st().opinion(&me, c) < 30)
            .collect();
        if !list.is_empty() {
            let target = list[self.roll("walk-in:from", list.len() as i32) as usize].clone();
            let genuine = self.roll("walk-in:genuine", 100) < 60;
            self.desk_matter(content, DilemmaKind::WalkIn { target, genuine });
        }
    }

    // ---- Governments left to themselves --------------------------------------

    /// Once a month for each of them, besides networks and operations.
    pub(in crate::strategy::statecraft) fn ai_service(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) {
        let Some(s) = self.service(id).cloned() else {
            return;
        };
        let influence = self.spare_influence(id);
        let rivals = self.sc().rivals(id).len() as i32;
        let poor = self.countries[id].available_cash().0 < self.bps(content, id, 150);
        if influence >= 50 && self.ai_chance(id, "service", 12) {
            let level = if poor { 0 } else { (1 + rivals).min(2) };
            if level != s.budget {
                self.ai_order(content, id, intel(I::SetBudget { level }));
            }
            let plot = self.politics_of(id).is_some_and(|p| p.plot_since.is_some());
            let powers = match (self.is_competitive(content, id), plot) {
                (false, true) => ServicePowers::Wide,
                _ => ServicePowers::Usual,
            };
            if powers != s.powers {
                self.ai_order(content, id, intel(I::SetPowers { powers }));
            }
            if s.chief.loyalty < 40
                && let Some(c) = self.chief_candidates(id).first()
            {
                self.ai_order(content, id, intel(I::ReplaceChief { quality: c.quality }));
            }
        }
        // Guard whatever was last hit.
        let hit = self
            .sc()
            .incidents
            .iter()
            .any(|i| &i.target == id && i.text.starts_with("Agents") && i.left <= -8);
        if influence >= 80 && hit && self.ai_chance(id, "sweep", 6) {
            self.ai_order(content, id, intel(I::Sweep));
        }
        self.ai_officers(content, id, influence);
    }
    fn ai_officers(&mut self, content: &Content, id: &CountryId, influence: i32) {
        let day = self.day;
        let mine: Vec<Officer> = self
            .esp()
            .officers
            .iter()
            .filter(|o| &o.owner == id)
            .cloned()
            .collect();
        if influence >= 80 && mine.len() < 2 && self.ai_chance(id, "hire", 15) {
            self.ai_order(content, id, intel(I::HireOfficer));
        }
        if influence >= 50
            && let Some(o) = mine.iter().find(|o| o.free(day))
            && self.ai_chance(id, "post", 25)
        {
            let place = self
                .sc()
                .networks
                .iter()
                .find(|n| &n.owner == id && self.esp().resident(id, &n.target).is_none())
                .map(|n| n.target.clone());
            if let Some(target) = place {
                let cover = if self.ties(id, &target) >= Ties::Charge {
                    [Cover::Diplomat, Cover::Diplomat, Cover::Business]
                        [self.roll(&format!("cover:{}", id.0), 3) as usize]
                } else {
                    Cover::FalseName
                };
                let officer = o.id;
                self.ai_order(
                    content,
                    id,
                    intel(I::PostOfficer {
                        officer,
                        target,
                        cover,
                    }),
                );
            }
        }
        for o in mine.iter().filter(|o| o.held_by.is_some()) {
            if influence < 40 || !self.ai_chance(id, "prisoner", 10) {
                continue;
            }
            let theirs = self
                .esp()
                .officers
                .iter()
                .find(|x| x.held_by.as_ref() == Some(id) && Some(&x.owner) == o.held_by.as_ref())
                .map(|x| x.id);
            // The player is never made to give up a prisoner without being asked.
            if o.held_by.as_ref() == Some(&self.player) {
                continue;
            }
            let ours = o.id;
            let done = theirs.is_some_and(|theirs| {
                self.ai_order(content, id, intel(I::SwapOfficers { ours, theirs }))
            });
            if !done {
                self.ai_order(content, id, intel(I::BuyBack { officer: ours }));
            }
        }
        let prisoner = self
            .esp()
            .officers
            .iter()
            .find(|o| o.held_by.as_ref() == Some(id) && !o.refused)
            .map(|o| o.id);
        if influence >= 70
            && let Some(officer) = prisoner
            && self.ai_chance(id, "turn", 6)
        {
            self.ai_order(content, id, intel(I::TurnOfficer { officer }));
        }
    }
    /// What a government would try against another, given how it feels about it.
    pub(in crate::strategy::statecraft) fn ai_methods(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
    ) -> Vec<OperationKind> {
        use OperationKind as K;
        let opinion = self.st().opinion(id, target);
        let mut list = if opinion <= -30 {
            vec![
                K::LeakScandal,
                K::SupportMovement,
                K::Sabotage,
                K::StealTechnology,
                K::TapCommunications,
                K::RecruitInsider,
                K::Disinformation,
                K::ExtractDefector,
            ]
        } else {
            vec![
                K::StealTechnology,
                K::InfluencePolitics,
                K::TapCommunications,
                K::RecruitInsider,
            ]
        };
        if opinion <= -45 {
            list.push(K::ForgeEvidence);
            list.push(K::ArmRebels);
        }
        if opinion <= -55 && self.assertiveness(content, id) >= 35 && self.shaky(target) {
            list.push(K::SupportCoup);
        }
        list.retain(|k| {
            self.network(id, target)
                .is_some_and(|n| n.strength >= k.strength_needed())
                && self.operation_legal(content, id, target, *k).is_ok()
        });
        list
    }
}
