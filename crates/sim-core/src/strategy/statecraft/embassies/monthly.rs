//! What happens to embassies by itself, and how governments left to themselves use them.
use super::orders::{RESTAFF_DAYS, later};
use super::*;
use crate::strategy::statecraft::ai::order;
use crate::strategy::statecraft::treaties::LowerFirst as _;
use EmbassyOrder as E;

/// The player is not troubled again before this many days.
const TROUBLE_REST: u32 = 90;
/// Governments left to themselves do not start a new quarrel with the same power sooner.
const QUARREL_REST: u32 = 540;

impl World {
    // ---- What the other cabinet intends --------------------------------------

    /// What `them` intends towards the player, read from the same rules they act on.
    pub(in crate::strategy::statecraft) fn cabinet_intention(
        &self,
        content: &Content,
        them: &CountryId,
    ) -> Option<Intention> {
        let me = &self.player;
        let state = self.st();
        if let Some(c) = self
            .sc()
            .crises
            .iter()
            .find(|c| c.leads(me).is_some() && c.leads(them).is_some())
        {
            let claimant = &c.claimant == them;
            return Some(Intention::Resolve {
                firm: !self.crisis_give_way(content, c, claimant, true).accepted(),
            });
        }
        let opinion = state.opinion(me, them);
        let rules = content.strategy.as_ref()?;
        let reach = Self::projection(self.nation(them)) >= 60
            || rules.adjacent(them, me)
            || rules.neighbourhood(them, me);
        if opinion <= 0
            && reach
            && self.assertiveness(content, them) >= 20
            && self.crisis_legal(content, them, me).is_ok()
        {
            let best = self
                .possible_demands(content, them, me)
                .into_iter()
                .map(|d| {
                    let draft = self.draft_crisis(content, them, me, &d);
                    let odds = self.crisis_give_way(content, &draft, false, false).score();
                    (odds + d.severity(), odds, d)
                })
                .filter(|x| x.1 >= -42)
                .max_by_key(|x| x.0);
            if let Some((_, _, demand)) = best {
                return Some(Intention::Demand(demand));
            }
        }
        let coldest = self
            .others(them)
            .into_iter()
            .min_by_key(|c| (state.opinion(them, c), c.clone()));
        if opinion <= -25 && coldest.as_ref() == Some(me) {
            return Some(Intention::Hostile);
        }
        if self.embassy_bar(content, me, them).is_ok()
            && !state.at_war(me, them)
            && !state.has_pact(me, them, Pact::Sanctions)
        {
            for pact in [Pact::Alliance, Pact::Nonaggression, Pact::Trade] {
                if !state.has_pact(me, them, pact)
                    && !(pact == Pact::Nonaggression && state.has_pact(me, them, Pact::Alliance))
                    && self.pact_acceptance(content, me, them, pact).accepted()
                {
                    return Some(Intention::WouldSign(pact));
                }
            }
        }
        None
    }
    pub fn intention_text(
        &self,
        content: &Content,
        them: &CountryId,
        intention: &Intention,
    ) -> String {
        let who = name(content, them);
        let text = match intention {
            Intention::Demand(d) => format!(
                "If {who} presses you, it will be with this demand: {}.",
                demand_text(content, d).to_lowercase_first()
            ),
            Intention::Resolve { firm: true } => {
                format!("The cabinet of {who} means to see this crisis through.")
            }
            Intention::Resolve { firm: false } => {
                format!("The cabinet of {who} is looking for a way out of this crisis.")
            }
            Intention::Hostile => format!("No government is less popular in {who} than yours."),
            Intention::WouldSign(p) => format!(
                "{who} would sign {} with you today.",
                match p {
                    Pact::Alliance => "an alliance",
                    Pact::Nonaggression => "a non-aggression pact",
                    Pact::Trade => "a trade agreement",
                    Pact::Sanctions => "nothing",
                }
            ),
        };
        crate::strategy::with_articles(&text)
    }

    // ---- Every day -----------------------------------------------------------

    pub(in crate::strategy::statecraft) fn embassies_daily(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<Reprisal> = self
            .em()
            .reprisals
            .iter()
            .filter(|r| r.day <= day)
            .cloned()
            .collect();
        self.em_mut().reprisals.retain(|r| r.day > day);
        for r in due {
            self.ai_order(
                content,
                &r.by,
                order(StatecraftOrder::Embassy(E::Expel { target: r.against })),
            );
        }
        self.settle_overdue_troubles(content);
    }
    fn settle_overdue_troubles(&mut self, content: &Content) {
        let day = self.day;
        let overdue: Vec<Trouble> = self
            .em()
            .troubles
            .iter()
            .filter(|t| t.expires <= day)
            .cloned()
            .collect();
        for t in overdue {
            let last = t.answers(&self.player).len() - 1;
            self.settle_trouble(content, t.id, last);
        }
    }
    /// Settle every incident now, as if its last day had come.
    pub(in crate::strategy) fn clear_embassy_desk(&mut self, content: &Content) {
        let day = self.day;
        let troubles = &mut self.em_mut().troubles;
        troubles.iter_mut().for_each(|t| t.expires = day);
        self.settle_overdue_troubles(content);
    }

    // ---- Every month ---------------------------------------------------------

    pub(in crate::strategy::statecraft) fn embassies_monthly(&mut self, content: &Content) {
        self.soothe();
        self.keep_houses(content);
        self.keep_regional(content);
        self.file_reports(content);
        self.brew_trouble(content);
    }
    /// Good diplomats help old grievances fade sooner than they would by themselves.
    fn soothe(&mut self) {
        let calm: Vec<i32> = self
            .sc()
            .incidents
            .iter()
            .map(|i| self.embassy_calm(&i.actor, &i.target))
            .collect();
        let list = &mut self.sc_mut().incidents;
        for (i, calm) in list.iter_mut().zip(calm) {
            if i.left < 0 {
                i.left = (i.left + calm).min(0);
            }
        }
        list.retain(|i| i.left != 0);
    }
    /// Postings end, empty desks are filled, expelled staff are replaced.
    fn keep_houses(&mut self, content: &Content) {
        let day = self.day;
        let player = self.player.clone();
        let links: Vec<(CountryId, CountryId)> = self
            .em()
            .links
            .iter()
            .filter(|l| l.level > Ties::Severed)
            .flat_map(|l| [(l.a.clone(), l.b.clone()), (l.b.clone(), l.a.clone())])
            .collect();
        let mut ended = vec![];
        for (owner, host) in links {
            let level = self.ties(&owner, &host);
            let mut back = false;
            {
                let post = self.em_mut().link_mut(&owner, &host).post_mut(&owner);
                if post.staff_lost > 0 && post.restaffed.is_none_or(|d| d <= day) {
                    post.staff_lost -= 1;
                    post.restaffed = (post.staff_lost > 0).then(|| later(day, RESTAFF_DAYS));
                }
                if post.recalled_until.is_some_and(|d| d <= day) {
                    post.recalled_until = None;
                    back = true;
                }
            }
            if back {
                let them = name(content, &host);
                self.event(&owner, false, format!("Your ambassador returns to {them}."));
            }
            if level < Ties::Embassy {
                continue;
            }
            let post = self.em().link(&owner, &host).expect("link").post(&owner);
            if let Some(a) = post.ambassador.as_ref().filter(|a| a.until <= day) {
                let who = a.name.clone();
                let post = self.em_mut().link_mut(&owner, &host).post_mut(&owner);
                post.ambassador = None;
                post.recalled_until = None;
                post.vacant_since = Some(day);
                if owner == player {
                    ended.push(format!("{who} in {}", name(content, &host)));
                }
            }
            let post = self.em().link(&owner, &host).expect("link").post(&owner);
            let waited = post
                .vacant_since
                .map_or(0, |d| day.units().saturating_sub(d.units()));
            let empty = post.ambassador.is_none();
            if empty && (owner != player || waited >= VACANCY_DAYS) {
                self.fill_post(content, &owner, &host);
            }
        }
        if !ended.is_empty() {
            self.event(
                &player,
                false,
                format!(
                    "A posting ends: {}. Choose who goes next, or the ministry will within {VACANCY_DAYS} days.",
                    and_list(&ended)
                ),
            );
        }
    }
    /// The ministry sends the most suitable name on its list.
    fn fill_post(&mut self, content: &Content, owner: &CountryId, host: &CountryId) {
        let hostile = self.st().opinion(owner, host) < -20;
        let trades = self.st().has_pact(owner, host, Pact::Trade);
        let taste = |c: Calling| match c {
            Calling::Career => 3,
            Calling::Trader => 1 + if trades { 4 } else { 0 },
            Calling::Confidant => 2,
            Calling::Spymaster => {
                if hostile {
                    5
                } else {
                    -2
                }
            }
            Calling::General => {
                if hostile {
                    4
                } else {
                    0
                }
            }
            Calling::Scholar => {
                if hostile {
                    2
                } else {
                    3
                }
            }
        };
        let Some(c) = self
            .ambassador_candidates(content, owner, host)
            .into_iter()
            .max_by_key(|c| (taste(c.calling), c.calling))
        else {
            return;
        };
        let day = self.day;
        if owner == &self.player {
            self.event(
                owner,
                false,
                format!(
                    "The ministry sends {} to the embassy in {}.",
                    c.name,
                    name(content, host)
                ),
            );
        }
        let post = self.em_mut().link_mut(owner, host).post_mut(owner);
        post.vacant_since = None;
        post.ambassador = Some(Ambassador {
            name: c.name,
            calling: c.calling,
            since: day,
            until: later(day, c.days),
        });
    }
    /// Houses in states that were occupied, annexed or signed away are closed.
    fn keep_regional(&mut self, content: &Content) {
        let lost: Vec<RegionalEmbassy> = self
            .em()
            .regional
            .iter()
            .filter(|r| {
                self.holder_of(&r.state).is_some_and(|(o, _)| o != r.owner)
                    || self.pledged_out(&r.owner, &r.state).is_some()
            })
            .cloned()
            .collect();
        for r in lost {
            self.em_mut().regional.retain(|x| x != &r);
            let place = target_name(content, &r.state);
            let player = r.owner == self.player;
            self.event(
                &r.owner,
                player,
                format!("Your regional embassy in {place} has to close."),
            );
        }
    }
    /// The player's ambassadors write home.
    fn file_reports(&mut self, content: &Content) {
        let me = self.player.clone();
        let day = self.day;
        let mut reports = BTreeMap::new();
        for host in self.others(&me) {
            let chance = self.warning_chance(&me, &host);
            if chance == 0 || self.roll(&format!("report:{}", host.0), 100) >= chance {
                continue;
            }
            if let Some(intention) = self.cabinet_intention(content, &host) {
                reports.insert(host, EmbassyReport { day, intention });
            }
        }
        // A demand in the making is worth a telegram; the rest can wait in the file.
        for (host, r) in &reports {
            let known = self
                .em()
                .reports
                .get(host)
                .is_some_and(|old| old.intention == r.intention);
            if matches!(r.intention, Intention::Demand(_)) && !known {
                let who = self.ambassador(&me, host).map(|a| a.name.clone());
                let text = self.intention_text(content, host, &r.intention);
                self.event(
                    &me,
                    false,
                    format!("Telegram from {}: {text}", who.unwrap_or_default()),
                );
            }
        }
        self.em_mut().reports = reports;
    }
    /// Now and then something goes wrong around an embassy.
    fn brew_trouble(&mut self, content: &Content) {
        use TroubleKind as K;
        let me = self.player.clone();
        let day = self.day;
        let mut cases: Vec<(i32, K, CountryId, CountryId)> = vec![];
        for them in self.others(&me) {
            let level = self.ties(&me, &them);
            if level < Ties::Charge || self.em().troubles.iter().any(|t| t.involves(&them)) {
                continue;
            }
            let opinion = self.st().opinion(&me, &them);
            let cold = (-opinion / 6).max(0);
            for (owner, host) in [(&me, &them), (&them, &me)] {
                let risk = match self.talent(owner, host).scandal {
                    0 => 8,
                    v => v,
                } + if level == Ties::Mission { 5 } else { 0 };
                let mut add = |kind: K, weight: i32| {
                    if weight > 0 {
                        cases.push((weight, kind, owner.clone(), host.clone()));
                    }
                };
                let spying = self.network(owner, host).map_or(0, |n| n.strength);
                add(K::Spies, risk * spying / 40);
                add(
                    K::Asylum,
                    if self.is_competitive(content, host) {
                        0
                    } else {
                        4 + cold
                    },
                );
                add(K::Crowd, cold + 2);
                add(K::Accident, risk / 2);
                add(K::Microphones, 2 + cold / 2);
                add(K::Prisoner, 3 + cold / 2);
                add(K::QuietWord, if opinion <= -15 { 5 } else { 0 });
            }
        }
        let rested = self
            .em()
            .last_trouble
            .is_none_or(|d| later(d, TROUBLE_REST) <= day);
        let total: i32 = cases.iter().map(|c| c.0).sum();
        // An ordinary network of embassies is in the news about twice a year.
        if rested && total > 0 && self.roll("embassy:trouble", 100) < (total / 25).clamp(12, 40) {
            let mut pick = self.roll("embassy:case", total);
            for (weight, kind, owner, host) in cases {
                pick -= weight;
                if pick < 0 {
                    self.open_trouble(content, kind, &owner, &host);
                    break;
                }
            }
        }
        // The others have such days among themselves too.
        if self.roll("embassy:elsewhere", 100) < 15 {
            let pairs: Vec<(CountryId, CountryId)> = self
                .em()
                .links
                .iter()
                .filter(|l| {
                    l.a != me
                        && l.b != me
                        && l.level >= Ties::Charge
                        && self.st().opinion(&l.a, &l.b) <= -15
                })
                .map(|l| (l.a.clone(), l.b.clone()))
                .collect();
            if !pairs.is_empty() {
                let (a, b) = &pairs[self.roll("embassy:pair", pairs.len() as i32) as usize];
                self.incident(a, b, "A scandal around an embassy", -5);
                if self.roll("embassy:after", 100) < 25 {
                    self.plan_reprisal(a, b);
                }
            }
        }
    }

    // ---- Governments left to themselves --------------------------------------

    /// Once a month for each government the player does not control: at most one step.
    pub(in crate::strategy::statecraft) fn ai_embassies(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) {
        if self.st().wars_of(id).next().is_some() {
            return;
        }
        let embassy = |w: &mut World, o: EmbassyOrder| {
            w.ai_order(content, id, order(StatecraftOrder::Embassy(o)))
        };
        // Bring people home from a quarrel that has cooled.
        let home: Vec<CountryId> = self
            .others(id)
            .into_iter()
            .filter(|c| {
                self.em()
                    .link(id, c)
                    .is_some_and(|l| l.post(id).recalled_until.is_some())
            })
            .collect();
        for c in home {
            if self.st().opinion(id, &c) > -30 || self.ai_chance(id, "send-back", 20) {
                embassy(self, E::SendBack { target: c });
                return;
            }
        }
        let rich = self.spare_influence(id);
        if self.ai_chance(
            id,
            "embassy-quarrel",
            3 + self.assertiveness(content, id) / 12,
        ) {
            let foe = self
                .others(id)
                .into_iter()
                .filter(|c| {
                    // One quarrel at a time: people need a rest before the next.
                    self.ties(id, c) >= Ties::Charge
                        && self
                            .em()
                            .link(id, c)
                            .and_then(|l| l.last_quarrel)
                            .is_none_or(|d| later(d, QUARREL_REST) <= self.day)
                })
                .min_by_key(|c| {
                    (
                        self.st().opinion(id, c) + self.roll(&format!("foe:{}:{}", id.0, c.0), 20),
                        c.clone(),
                    )
                });
            if let Some(target) = foe {
                let opinion = self.st().opinion(id, &target);
                let rival = self.sc().is_rival(id, &target);
                let draw = self.roll(&format!("ladder:{}", id.0), 100);
                let step = if opinion <= -80 && rival && draw < 30 {
                    Some(E::Sever { target })
                } else if opinion <= -60 && draw < 55 {
                    Some(E::Lower { target })
                } else if opinion <= -45 && draw < 75 {
                    Some(E::Expel { target })
                } else if opinion <= -32 {
                    if draw < 60 {
                        Some(E::Recall { target })
                    } else {
                        Some(E::Summon { target })
                    }
                } else {
                    None
                };
                if let Some(step) = step
                    && rich >= 20
                    && embassy(self, step)
                {
                    return;
                }
            }
        }
        // Goodwill kept for a crisis or a war comes before new houses.
        if rich < 80 {
            return;
        }
        if self.ai_chance(id, "embassy-raise", 5) {
            let mut best: Option<(i32, CountryId)> = None;
            for c in self.others(id) {
                let Some(next) = self.ties(id, &c).raised() else {
                    continue;
                };
                // Large missions are for real friends only.
                if next == Ties::Mission && self.st().opinion(id, &c) < 60 {
                    continue;
                }
                let willing = self.raise_answer(content, &c, id, next).score();
                let theirs = self.raise_answer(content, id, &c, next).score();
                // Mending a broken line comes before enlarging a good one.
                let score = willing
                    + 12 * (Ties::Mission as i32 - next as i32)
                    + self.roll(&format!("raise:{}:{}", id.0, c.0), 12);
                if willing >= 0
                    && (theirs >= 0 || c == self.player)
                    && best.as_ref().is_none_or(|b| score > b.0)
                    && self
                        .embassy_terms(content, id, &E::Raise { target: c.clone() })
                        .is_ok()
                {
                    best = Some((score, c));
                }
            }
            if let Some((_, target)) = best
                && embassy(self, E::Raise { target })
            {
                return;
            }
        }
        if rich >= 90 && self.ai_chance(id, "embassy-visit", 8) {
            let mut best: Option<(i32, CountryId)> = None;
            for c in self.others(id) {
                if self.visit_answer(content, id, &c).accepted()
                    && self
                        .embassy_terms(content, id, &E::Visit { target: c.clone() })
                        .is_ok()
                {
                    // Cold but willing hosts are worth the most.
                    let score = -self.st().opinion(id, &c) / 4
                        + self.roll(&format!("visit:{}:{}", id.0, c.0), 40);
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        best = Some((score, c));
                    }
                }
            }
            if let Some((_, target)) = best
                && embassy(self, E::Visit { target })
            {
                return;
            }
        }
        if self.ai_chance(id, "regional", 7) {
            let threatened = self
                .st()
                .minors
                .keys()
                .filter(|code| {
                    let mine = self.share_in(id, code);
                    (25..=75).contains(&mine)
                })
                .map(|code| {
                    let weight = content
                        .strategy
                        .as_ref()
                        .and_then(|s| s.minor(code))
                        .map_or(0, |m| m.weight);
                    (weight * self.share_in(id, code), code.clone())
                })
                .filter(|(_, code)| {
                    self.embassy_terms(
                        content,
                        id,
                        &E::OpenRegional {
                            state: code.clone(),
                        },
                    )
                    .is_ok()
                })
                .max();
            if let Some((_, state)) = threatened {
                embassy(self, E::OpenRegional { state });
            }
        }
    }
}
