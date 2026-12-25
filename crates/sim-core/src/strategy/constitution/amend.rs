//! Changing one article: who has to agree, how the votes are counted, and what happens to
//! a government that goes around them.
use super::*;

simple_enum!(
    /// How a government tries to change the constitution.
    AmendRoute {
        Regular => "Regular procedure",
        Assembly => "Constituent assembly",
        Decree => "Decree of the ruler",
        Breach => "Act against the constitution",
    }
);
simple_enum!(
    /// Whose answer is awaited.
    AmendStep {
        Drafting => "Drafting",
        Chamber => "Vote in the chamber",
        Territories => "Consent of the regions",
        Plebiscite => "Referendum",
        Delegates => "Vote of the delegates",
        Signing => "Signature",
        Obedience => "Will the state obey?",
    }
);
impl AmendRoute {
    pub fn text(self) -> &'static str {
        match self {
            Self::Regular => "Follow the article on amendment.",
            Self::Assembly => {
                "Elect delegates to rewrite the article. Slow, and open even to protected articles."
            }
            Self::Decree => "The ruler signs. Only where the constitution allows it.",
            Self::Breach => {
                "Announce the change without asking. Officers, officials and judges decide whether it holds."
            }
        }
    }
}
/// The change now being decided.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Amendment {
    pub to: Provision,
    pub route: AmendRoute,
    pub started: CampaignDay,
    pub step: u8,
    /// Day of the next decision.
    pub next: CampaignDay,
    /// Points won by campaigning, on every count to come.
    pub campaign: i32,
    pub tallies: Vec<AmendTally>,
}
/// A counted vote.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AmendTally {
    pub day: CampaignDay,
    pub body: String,
    /// Tenths of a percent in favour.
    pub yes: i32,
    /// Percent needed.
    pub need: i32,
}
/// One stop on the way, with today's forecast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmendStage {
    pub step: AmendStep,
    pub body: String,
    pub days: u32,
    /// Which chamber votes.
    pub house: usize,
    /// Percent needed; 0 where nobody votes.
    pub need: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmendmentOutlook {
    pub stages: Vec<(AmendStage, Reasons)>,
    /// Percent chance of passing every stop.
    pub chance: i32,
    pub days: u32,
}
/// Points by which a count can miss its forecast, either way.
const SURPRISE: i32 = 5;
pub const AMEND_REST_DAYS: u32 = 730;

/// Chance in percent that a forecast reaches what is needed.
fn reach(yes: i32, need: i32) -> i32 {
    // Of 2 * SURPRISE + 1 equally likely results, those that are enough.
    let enough = (yes + SURPRISE - need + 1).clamp(0, 2 * SURPRISE + 1);
    100 * enough / (2 * SURPRISE + 1)
}
fn sum(list: &Reasons) -> i32 {
    list.iter().map(|(_, v)| v).sum()
}
impl World {
    /// Whether an article may be changed this way at all.
    pub fn amendment_bar(
        &self,
        id: &CountryId,
        to: Provision,
        route: AmendRoute,
    ) -> Result<(), String> {
        let b = self.charter(id);
        let p = self.polity(id);
        let article = to.article();
        if b.has(to) {
            return Err("Already in the constitution.".into());
        }
        if let Some(a) = &b.amendment {
            return Err(format!(
                "{} is still being decided.",
                a.to.article().label()
            ));
        }
        if p.transition.is_some() || p.upheaval.is_some() {
            return Err("The state must settle before it can change its constitution.".into());
        }
        // Ending or founding a monarchy goes through its own campaign and referendum.
        if article == Article::Form || !to.suits(&p.regime) {
            return Err("This changes who governs. Prepare a transformation instead.".into());
        }
        if article == Article::HeadChoice && b.crowned() {
            return Err("The crown is inherited. Change the form of state first.".into());
        }
        if to == Provision::Hereditary {
            return Err(
                "Only a monarchy has an inherited office. Change the form of state.".into(),
            );
        }
        if let Some(day) = p.cooldowns.get(&amend_key(article)) {
            return Err(format!("This article is settled until {}.", spelled(*day)));
        }
        if route == AmendRoute::Decree
            && let Some(day) = p.cooldowns.get(DECREE_KEY)
        {
            return Err(format!(
                "Officials and courts still work through the last decree. The next can follow on {}.",
                spelled(*day)
            ));
        }
        let rule = b.provision(Article::Amending);
        match route {
            AmendRoute::Regular if b.entrenched.contains(&article) => Err(
                "The constitution protects this article. Only a constituent assembly can change it."
                    .into(),
            ),
            AmendRoute::Regular if rule == Provision::ByDecree => {
                Err("The constitution knows no vote. The ruler changes it by decree.".into())
            }
            AmendRoute::Decree if rule != Provision::ByDecree => {
                Err("The constitution does not allow amendment by decree.".into())
            }
            AmendRoute::Assembly if !p.regime.competitive() => Err(
                "Nobody would believe a free assembly under this system of rule.".into(),
            ),
            _ => Ok(()),
        }
    }
    /// Every stop on the way, in order.
    pub fn amendment_road(&self, id: &CountryId, route: AmendRoute) -> Vec<AmendStage> {
        let p = self.polity(id);
        let stage = |step: AmendStep, body: &str, days, need| AmendStage {
            step,
            body: body.into(),
            days,
            house: 0,
            need,
        };
        let vote = || stage(AmendStep::Plebiscite, "Referendum", 90, 50);
        match route {
            AmendRoute::Decree => vec![stage(AmendStep::Signing, "Signature of the ruler", 14, 0)],
            AmendRoute::Breach => vec![stage(
                AmendStep::Obedience,
                "Officers, officials and judges",
                10,
                50,
            )],
            AmendRoute::Assembly => vec![
                stage(AmendStep::Drafting, "Election of delegates", 180, 0),
                stage(AmendStep::Delegates, "Constituent assembly", 270, 60),
                vote(),
            ],
            AmendRoute::Regular => {
                use Provision as P;
                let rule = self.provision(id, Article::Amending);
                let need = match rule {
                    P::SimpleMajority => 50,
                    P::ThreeFifths => 60,
                    _ => 66,
                };
                let mut road = vec![stage(AmendStep::Drafting, "Committee", 60, 0)];
                for (i, c) in p.chambers.iter().enumerate() {
                    if c.power == ChamberPower::Advisory
                        || rule == P::SimpleMajority && c.power == ChamberPower::Delay
                    {
                        continue;
                    }
                    road.push(AmendStage {
                        house: i,
                        ..stage(AmendStep::Chamber, &c.name, 60, need)
                    });
                }
                if road.len() == 1 {
                    road.push(stage(AmendStep::Delegates, "National council", 60, need));
                }
                match rule {
                    P::TwoThirdsRegions => {
                        road.push(stage(AmendStep::Territories, "Regions", 240, 66));
                    }
                    P::TwoThirdsReferendum => road.push(vote()),
                    _ => {}
                }
                road
            }
        }
    }
    /// Forecast of one count, in percent of votes in favour, reason by reason.
    pub fn amendment_reasons(
        &self,
        id: &CountryId,
        to: Provision,
        stage: &AmendStage,
        campaign: i32,
    ) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let b = self.charter(id);
        let backing = self.provision_backing(id, to);
        let mut out: Reasons = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        let own = !matches!(stage.step, AmendStep::Drafting | AmendStep::Signing);
        if own && self.own_term(id, to) {
            add("The government lengthens its own term", -10);
        }
        match stage.step {
            AmendStep::Drafting | AmendStep::Signing => {}
            AmendStep::Chamber => {
                let house = &p.chambers[stage.house];
                let (mut own, mut whip, mut rest) = (0, 0, 0);
                for bench in &house.benches {
                    let lead = c.coalition.contains(&bench.party) || c.ruling_party == bench.party;
                    let view = self.party_provision_view(id, &bench.party, to);
                    own += bench.seats * (50 + view / 3).clamp(0, 100);
                    if !p.regime.competitive() {
                        rest += bench.seats * 34;
                    } else if lead {
                        whip += bench.seats * 24;
                    } else {
                        rest -= bench.seats * 10;
                    }
                }
                add("What the parties want", own / house.seats);
                add("Discipline of the government benches", whip / house.seats);
                if p.regime.competitive() {
                    add("Opposition benches", rest / house.seats);
                } else {
                    add("Deputies chosen to agree", rest / house.seats);
                }
                add("Standing of the government", (p.legitimacy - 50) / 6);
            }
            AmendStep::Territories => {
                let (held, all) = self.regional_balance(id);
                add("An open question", 44);
                if all > 0 {
                    add(
                        "Regions governed by the ruling parties",
                        (held * 100 / all - 40) / 3,
                    );
                }
                add("What people want", backing / 5);
                if to.article() == Article::Territory {
                    let axis = CultureAxis::Autonomy as usize;
                    add("What regions gain or lose", {
                        let now = b.provision(Article::Territory).definition().weights[axis];
                        5 * (to.definition().weights[axis] - now)
                    });
                }
                add("Campaign", campaign / 2);
            }
            AmendStep::Plebiscite => {
                add("Reluctance to change the constitution", 46);
                add("What people want", (backing / 4).clamp(-35, 35));
                add("Popularity of the government", (c.approval - 50) / 3);
                add("Campaign", campaign);
            }
            AmendStep::Delegates => {
                add("Delegates without a firm view", 50);
                add("Groups behind the change", (backing / 4).clamp(-35, 35));
                add("Standing of the government", (p.legitimacy - 50) / 5);
                add("Campaign", campaign / 2);
            }
            AmendStep::Obedience => {
                add("Habit of obeying", 45);
                add(
                    "Officers",
                    (p.group(GroupKind::Security).mood - 50)
                        * self.group_strength(id, GroupKind::Security).min(25)
                        / 25
                        / 2,
                );
                add(
                    "Officials",
                    (p.group(GroupKind::CivilService).mood - 50) / 4,
                );
                if p.regime.competitive() {
                    add("Standing of the government", (p.legitimacy - 50) / 3);
                } else {
                    add("Loyalty of the inner circle", (p.loyalty - 50) / 2);
                }
                add("Strength of the courts", -b.capacity.courts / 40);
                add(
                    "Habit of elections",
                    -(b.culture.value(CultureAxis::Elections) - 250).max(0) / 25,
                );
                add("What people want", (backing / 5).clamp(-30, 30));
            }
        }
        out
    }
    /// How a party's benches see a change of one article, from −150 to 150.
    pub fn party_provision_view(&self, id: &CountryId, party: &PartyId, to: Provision) -> i32 {
        let p = self.polity(id);
        let bloc: Vec<GroupKind> = p
            .party(party)
            .filter(|_| p.regime.competitive())
            .map(|x| x.speaks_for.clone())
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| p.coalition.clone());
        if p.party(party).is_none() {
            return self.provision_backing(id, to) / 2;
        }
        bloc.iter()
            .map(|k| 50 * self.provision_lean(id, *k, to))
            .sum::<i32>()
            / bloc.len().max(1) as i32
    }
    pub fn amendment_outlook(
        &self,
        id: &CountryId,
        to: Provision,
        route: AmendRoute,
    ) -> AmendmentOutlook {
        let (mut chance, mut days) = (1000, 0);
        let stages = self
            .amendment_road(id, route)
            .into_iter()
            .map(|s| {
                let reasons = self.amendment_reasons(id, to, &s, 0);
                if s.need > 0 {
                    chance = chance * reach(sum(&reasons), s.need) / 100;
                }
                days += s.days;
                (s, reasons)
            })
            .collect();
        AmendmentOutlook {
            stages,
            chance: chance / 10,
            days,
        }
    }
    /// The stop the change under way is waiting at, with its forecast.
    pub fn amendment_now(&self, id: &CountryId) -> Option<(AmendStage, Reasons)> {
        let a = self.basic_law(id)?.amendment.as_ref()?;
        let mut road = self.amendment_road(id, a.route);
        // Houses can be merged or closed while a change is under way.
        let at = usize::from(a.step).min(road.len() - 1);
        let stage = road.swap_remove(at);
        let reasons = self.amendment_reasons(id, a.to, &stage, a.campaign);
        Some((stage, reasons))
    }
    pub(in crate::strategy) fn begin_amendment(
        &mut self,
        id: &CountryId,
        to: Provision,
        route: AmendRoute,
    ) {
        let day = self.day;
        let first = self.amendment_road(id, route)[0].days;
        self.charter_mut(id).amendment = Some(Amendment {
            to,
            route,
            started: day,
            step: 0,
            next: CampaignDay::new(day.units() + first),
            campaign: 0,
            tallies: vec![],
        });
        let text = format!(
            "A change of the constitution is proposed. {}: {}.",
            to.article().label(),
            to.label().to_lowercase()
        );
        self.record_politics(id, true, text);
    }
    /// Every day: hold the votes that are due.
    pub(in crate::strategy) fn step_amendment(&mut self, content: &Content, id: &CountryId) {
        let Some(a) = self.charter(id).amendment.clone() else {
            return;
        };
        if !a.to.suits(&self.polity(id).regime) || self.charter(id).has(a.to) {
            self.charter_mut(id).amendment = None;
            return;
        }
        if a.next > self.day {
            return;
        }
        let (stage, reasons) = self.amendment_now(id).expect("a change under way");
        let day = self.day;
        if stage.need > 0 {
            let draw = self.roll(&format!("amend:{}:{}", id.0, a.step), 20 * SURPRISE + 1);
            let yes = (sum(&reasons) * 10 + draw - 10 * SURPRISE).clamp(10, 990);
            let tally = AmendTally {
                day,
                body: stage.body.clone(),
                yes,
                need: stage.need,
            };
            let passed = yes > stage.need * 10 || stage.need != 50 && yes == stage.need * 10;
            self.charter_mut(id)
                .amendment
                .as_mut()
                .expect("amendment")
                .tallies
                .push(tally);
            let result = format!(
                "{}: {}.{}% for {}, {}% needed.",
                stage.body,
                yes / 10,
                yes % 10,
                a.to.label().to_lowercase(),
                stage.need
            );
            self.record_politics(id, true, result.clone());
            if !passed {
                self.lose_amendment(content, id, &a, result);
                return;
            }
        }
        let road = self.amendment_road(id, a.route);
        let step = usize::from(a.step) + 1;
        if let Some(next) = road.get(step) {
            let next = CampaignDay::new(day.units() + next.days);
            let now = self.charter_mut(id).amendment.as_mut().expect("amendment");
            now.step = step as u8;
            now.next = next;
            return;
        }
        self.charter_mut(id).amendment = None;
        self.settle_amendment(content, id, a.to, a.route);
    }
    fn lose_amendment(&mut self, content: &Content, id: &CountryId, a: &Amendment, how: String) {
        self.charter_mut(id).amendment = None;
        self.set_politics_cooldown(id, amend_key(a.to.article()), AMEND_REST_DAYS);
        self.note_constitution(id, format!("Rejected. {how}"));
        if a.route != AmendRoute::Breach {
            let why = "The constitution was not changed";
            self.group_remember(id, MemoryTopic::Legitimacy, -5, 540, why);
            return;
        }
        // The state did not obey. Nobody forgets who gave the order.
        let why = "An attack on the constitution";
        self.group_remember(id, MemoryTopic::Legitimacy, -22, 1095, why);
        self.group_remember(id, MemoryTopic::Unrest, 22, 540, why);
        self.group_remember(id, MemoryTopic::Loyalty, -18, 720, why);
        for k in [
            GroupKind::Civic,
            GroupKind::Professionals,
            GroupKind::CivilService,
        ] {
            self.group_remember(id, MemoryTopic::Group(k), -15, 1095, why);
        }
        self.world_opinion(id, -5);
        if self.polity(id).regime.competitive() {
            self.call_early_election(id);
        }
        let place = super::super::views::name(content, id);
        self.world_politics(
            id,
            &format!("Officials in {place} refuse an order against the constitution."),
        );
    }
    /// Write a new value into the constitution and draw the consequences.
    pub(in crate::strategy) fn settle_amendment(
        &mut self,
        content: &Content,
        id: &CountryId,
        to: Provision,
        route: AmendRoute,
    ) {
        for k in GroupKind::ALL {
            let lean = self.provision_lean(id, *k, to);
            let weight = if route == AmendRoute::Breach && lean < 0 {
                6
            } else {
                3
            };
            if lean != 0 {
                let why = format!("Constitution: {}", to.label().to_lowercase());
                self.group_remember(id, MemoryTopic::Group(*k), weight * lean, 1095, &why);
            }
        }
        match route {
            AmendRoute::Breach => {
                let why = "Power taken against the constitution";
                self.group_remember(id, MemoryTopic::Legitimacy, -14, 1460, why);
                self.group_remember(id, MemoryTopic::Unrest, 12, 540, why);
                self.world_opinion(id, -6);
                let b = self.charter_mut(id);
                b.capacity.courts = (b.capacity.courts - 60).max(0);
            }
            AmendRoute::Decree => {
                self.group_remember(id, MemoryTopic::Legitimacy, -3, 365, "Changed by decree");
                self.set_politics_cooldown(id, DECREE_KEY.into(), DECREE_REST_DAYS);
            }
            _ => {
                let why = "A constitution changed by its own rules";
                self.group_remember(id, MemoryTopic::Legitimacy, 5, 540, why);
            }
        }
        self.postpone_vote(id, to);
        self.write_provision(content, id, to);
        self.set_politics_cooldown(id, amend_key(to.article()), AMEND_REST_DAYS);
        let text = format!(
            "{}: {} ({}).",
            to.article().label(),
            to.label().to_lowercase(),
            route.label().to_lowercase()
        );
        self.note_constitution(id, text.clone());
        self.record_politics(id, true, format!("The constitution changes. {text}"));
        let place = super::super::views::name(content, id);
        self.world_politics(id, &format!("{place} changes its constitution. {text}"));
        self.refresh_effects(content, id);
    }
    /// The change itself: the article, whatever hangs on it, and laws that no longer fit.
    pub(in crate::strategy) fn write_provision(
        &mut self,
        content: &Content,
        id: &CountryId,
        to: Provision,
    ) {
        let regime = self.polity(id).regime.clone();
        let b = self.charter_mut(id);
        b.provisions.insert(to.article(), to);
        settle_crown(&mut b.provisions, &regime);
        if to.article() == Article::Form && to == Provision::ConstitutionalCrown {
            b.provisions
                .insert(Article::HeadPowers, Provision::Ceremonial);
        }
        if to.article() == Article::Houses {
            let d = content.country(id).expect("country");
            self.polity_mut(id).rebuild_houses(d, to);
        }
        self.fit_laws(id);
        self.refresh_crown(id);
    }
    /// Replace laws an article no longer allows by the nearest one that fits.
    pub(in crate::strategy) fn fit_laws(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let mut next = vec![];
        for law in p.statutes().skip(1) {
            if self.law_conflict(id, law).is_none() {
                continue;
            }
            let fits = law
                .category()
                .laws()
                .map(|d| d.law)
                .filter(|l| l.suits(&p.regime).is_ok() && self.law_conflict(id, *l).is_none())
                .min_by_key(|l| (*l as i32 - law as i32).abs());
            next.extend(fits);
        }
        for law in next {
            self.install_law(id, law, vec![]);
            let text = format!("{} follows from the constitution.", law.label());
            self.record_politics(id, false, text);
        }
        self.prune_movements(id);
    }
}
/// Days a ruler waits between two decrees about the constitution.
const DECREE_REST_DAYS: u32 = 300;
const DECREE_KEY: &str = "amend:decree";
pub(in crate::strategy) fn amend_key(article: Article) -> String {
    format!("amend:{}", article.key())
}
