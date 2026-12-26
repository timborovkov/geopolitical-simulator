//! Nuclear promises: the world treaties, articles between two governments, inspection,
//! cheating, disarmament and bargains.
use super::*;

simple_enum!(
    NuclearAccord { NonProliferation => "Non-proliferation treaty", TestBan => "Test ban" }
);
impl NuclearAccord {
    pub fn about(self) -> &'static str {
        match self {
            Self::NonProliferation => {
                "Members without weapons promise never to get them and let inspectors in. The five recognised powers promise not to help others and to work for disarmament."
            }
            Self::TestBan => {
                "Members promise never to test. It is a world norm even where it is not yet law."
            }
        }
    }
}
simple_enum!(
    AccordStage { Outside => "Outside", Signed => "Signed, not ratified", Member => "Member" }
);
// The macro above takes no attribute on a variant.
#[allow(clippy::derivable_impls)]
impl Default for AccordStage {
    fn default() -> Self {
        Self::Outside
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccordStanding {
    pub stage: AccordStage,
    /// Last change of standing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<CampaignDay>,
    /// Notice of withdrawal has been given; it takes effect on this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaving: Option<CampaignDay>,
}
impl AccordStanding {
    pub(super) fn since(stage: AccordStage, day: CampaignDay) -> Self {
        Self {
            stage,
            since: Some(day),
            leaving: None,
        }
    }
}
/// Days between notice and the end of membership.
pub const ACCORD_NOTICE_DAYS: u32 = 90;
/// Days a whole arsenal takes to be taken apart under inspection.
pub const DISARMAMENT_DAYS: u32 = 1080;
/// The five powers the non-proliferation treaty recognises.
pub const RECOGNISED_POWERS: [&str; 5] = ["CHN", "FRA", "GBR", "RUS", "USA"];
/// Highest missile defence a treaty limit allows.
pub const SHIELD_LIMIT: i32 = 8;

/// One nuclear promise in a treaty between two governments.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum NuclearArticle {
    /// The giver stops its programme.
    Freeze,
    /// The giver takes its whole arsenal and programme apart.
    GiveUp,
    /// The giver stays at or under this strength.
    Limit {
        cap: i32,
    },
    /// The giver cuts its arsenal step by step.
    Cut,
    NoTests,
    NoFirstUse,
    /// The taker's inspectors may look.
    Inspections,
    ShieldLimit,
    Hotline,
    /// The giver joins the non-proliferation treaty.
    JoinTreaty,
    /// The giver helps the taker's programme, in secret.
    Assistance,
    /// The giver promises to protect the taker.
    Guarantee,
}
impl NuclearArticle {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Freeze => "Freeze the weapons programme",
            Self::GiveUp => "Give up nuclear weapons",
            Self::Limit { .. } => "Nuclear arms limit",
            Self::Cut => "Staged nuclear cuts",
            Self::NoTests => "No nuclear tests",
            Self::NoFirstUse => "No first use",
            Self::Inspections => "Nuclear inspections",
            Self::ShieldLimit => "Limit on missile defence",
            Self::Hotline => "Direct line",
            Self::JoinTreaty => "Join the non-proliferation treaty",
            Self::Assistance => "Secret nuclear help",
            Self::Guarantee => "Nuclear protection",
        }
    }
    pub fn text(&self) -> String {
        match self {
            Self::Limit { cap } => format!("{}: strength {cap}", self.label()),
            _ => self.label().into(),
        }
    }
    pub(in crate::strategy) fn about(&self) -> &'static str {
        match self {
            Self::Freeze => {
                "Work stops where it stands. Inspectors or spies find out if it goes on."
            }
            Self::GiveUp => "Taken apart over three years. A programme ends at once.",
            Self::Limit { .. } => "Building past the limit breaks the treaty once it is found out.",
            Self::Cut => "The giver takes a tenth out of service every year.",
            Self::NoTests => "A test ends the treaty at once.",
            Self::NoFirstUse => "Real orders that say otherwise cost trust if they leak.",
            Self::Inspections => "Cheating by the giver is found out far sooner.",
            Self::ShieldLimit => "Keeps each side's second strike believable.",
            Self::Hotline => {
                "In a crisis either leader can call. The line stays after the treaty ends."
            }
            Self::JoinTreaty => "Lets international inspectors in.",
            Self::Assistance => {
                "Speeds the taker's programme. If it comes out, the giver answers for it too."
            }
            Self::Guarantee => "The giver's weapons stand behind the taker.",
        }
    }
    /// Which promise this is, apart from the numbers of the trade articles.
    pub(in crate::strategy) fn kind(&self) -> u8 {
        100 + match self {
            Self::Freeze => 0,
            Self::GiveUp => 1,
            Self::Limit { .. } => 2,
            Self::Cut => 3,
            Self::NoTests => 4,
            Self::NoFirstUse => 5,
            Self::Inspections => 6,
            Self::ShieldLimit => 7,
            Self::Hotline => 8,
            Self::JoinTreaty => 9,
            Self::Assistance => 10,
            Self::Guarantee => 11,
        }
    }
    pub(in crate::strategy) fn sane(&self) -> bool {
        match self {
            Self::Limit { cap } => (1..=300).contains(cap),
            _ => true,
        }
    }
}
/// What a government asks of a proliferator, softest first.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum NuclearAsk {
    Inspectors,
    Freeze,
    GiveUp,
}
impl NuclearAsk {
    pub const ALL: [Self; 3] = [Self::Inspectors, Self::Freeze, Self::GiveUp];
    pub fn label(self) -> &'static str {
        match self {
            Self::Inspectors => "Admit inspectors",
            Self::Freeze => "Freeze the programme",
            Self::GiveUp => "Give it all up",
        }
    }
}
/// Weapons, or the road to them, for something in return.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuclearBargain {
    pub ask: NuclearAsk,
    /// The other side lifts its sanctions.
    pub lift: bool,
    /// Yearly aid is not promised, only one payment in sizes 0 through 3.
    pub aid: i32,
    pub guarantee: bool,
}

impl World {
    /// Promises worth putting on the table between these two, giver first.
    pub fn nuclear_options(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
    ) -> Vec<TreatyArticle> {
        use NuclearArticle as N;
        let g = self.nuclear_nation(giver);
        let mut list = vec![N::Freeze, N::GiveUp];
        if g.armed() {
            list.extend([
                N::Limit {
                    cap: round_to_five(g.total()),
                },
                N::Cut,
            ]);
        }
        list.extend([
            N::NoTests,
            N::NoFirstUse,
            N::Inspections,
            N::ShieldLimit,
            N::Hotline,
            N::JoinTreaty,
            N::Assistance,
            N::Guarantee,
        ]);
        list.into_iter()
            .map(TreatyArticle::Nuclear)
            .filter(|x| self.article_legal(content, giver, taker, x).is_ok())
            .collect()
    }
    pub(in crate::strategy) fn nuclear_article_legal(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &NuclearArticle,
    ) -> Result<(), String> {
        use NuclearArticle as N;
        let (g, t) = (self.nuclear_nation(giver), self.nuclear_nation(taker));
        let (who, them) = (name(content, giver), name(content, taker));
        let need = |ok: bool, text: String| if ok { Ok(()) } else { Err(text) };
        match article {
            N::Freeze => need(
                g.programme.as_ref().is_some_and(|p| {
                    !p.frozen
                        && (p.open
                            || p.exposed
                            || self.programme_suspicion(taker, giver) >= SUSPECT_AT)
                }),
                format!("Nobody can show that {who} runs a weapons programme."),
            ),
            N::GiveUp => need(
                g.disarming.is_none()
                    && (g.armed() && !g.undeclared
                        || g.programme.as_ref().is_some_and(|p| {
                            p.open
                                || p.exposed
                                || self.programme_suspicion(taker, giver) >= SUSPECT_AT
                        })),
                format!("{who} has nothing it admits to giving up."),
            ),
            N::Limit { cap } => need(
                g.armed() && !g.undeclared && *cap * 2 >= g.total(),
                format!("{who} has no arsenal such a limit would fit."),
            ),
            N::Cut => need(
                g.total() >= 5 && g.disarming.is_none(),
                format!("The arsenal of {who} is too small to cut in steps."),
            ),
            N::NoTests => need(
                g.armed() || g.programme.is_some(),
                format!("{who} has nothing to test."),
            ),
            N::NoFirstUse | N::ShieldLimit => need(
                g.armed() && t.armed(),
                "Both governments need nuclear weapons for this promise.".into(),
            ),
            N::Inspections => need(
                g.armed() || g.programme.is_some() || !g.policy.inspectors,
                format!("Inspectors already go where they like in {who}."),
            ),
            N::Hotline => need(
                (g.armed() || t.armed()) && !self.nuclear_hotline(giver, taker),
                if g.armed() || t.armed() {
                    "A direct line already runs between the two capitals.".into()
                } else {
                    "Neither government has nuclear weapons.".into()
                },
            ),
            N::JoinTreaty => {
                if g.member(NuclearAccord::NonProliferation) {
                    return Err(format!("{who} is a member already."));
                }
                need(
                    !g.armed() || RECOGNISED_POWERS.contains(&giver.0.as_str()),
                    format!("{who} would have to give up its weapons first."),
                )
            }
            N::Assistance => {
                need(
                    g.armed() || g.civil >= 60,
                    format!("{who} knows too little to be of help."),
                )?;
                need(
                    t.programme.as_ref().is_some_and(|p| p.help.is_none()),
                    format!("{them} has no programme to help."),
                )
            }
            N::Guarantee => {
                need(g.armed(), format!("{who} has no nuclear weapons."))?;
                need(!t.armed(), format!("{them} has weapons of its own."))?;
                need(
                    !g.policy.umbrella.contains(taker),
                    format!("{who} already protects {them}."),
                )
            }
        }
    }
    pub(in crate::strategy) fn nuclear_article_points(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &NuclearArticle,
        for_giver: bool,
    ) -> i32 {
        use NuclearArticle as N;
        let (g, t) = (self.nuclear_nation(giver), self.nuclear_nation(taker));
        let temper = self.assertiveness(content, giver);
        let fear = (-self.st().opinion(giver, taker)).max(0) / 6;
        let near = self.nuclear_neighbours(content, giver, taker);
        let stage = g.programme.as_ref().map_or(0, |p| 1 + p.stage as i32);
        match (article, for_giver) {
            (N::Freeze, true) => -8 - 4 * stage - temper / 4,
            (N::Freeze, false) => 10 + 3 * stage + fear + if near { 8 } else { 0 },
            (N::GiveUp, true) => {
                if g.armed() {
                    -70 - g.total().min(60) - temper / 2
                } else {
                    -14 - 7 * stage - temper / 3
                }
            }
            (N::GiveUp, false) => 22 + 5 * stage + fear + g.total().min(30),
            (N::Limit { cap }, true) => -3 - ((g.total() + 6 - cap).max(0)) / 2,
            (N::Limit { .. }, false) => 5 + i32::from(t.armed()) * 4 + fear / 2,
            (N::Cut, true) => {
                // The largest arsenals lose least by a cut.
                -12 - temper / 8 + g.total() / 12
            }
            (N::Cut, false) => 9 + i32::from(t.armed()) * 4 + fear / 2,
            (N::NoTests, true) => {
                if g.tested {
                    -4
                } else {
                    -14
                }
            }
            (N::NoTests, false) => 6,
            (N::NoFirstUse, true) => {
                if g.doctrine.first() {
                    -9
                } else {
                    0
                }
            }
            (N::NoFirstUse, false) => 7,
            (N::Inspections, true) => {
                -5 - if g.policy.openness == NuclearOpenness::Secret {
                    8
                } else {
                    0
                }
            }
            (N::Inspections, false) => 6 + fear / 3,
            (N::ShieldLimit, true) => -4 - g.shield / 4,
            (N::ShieldLimit, false) => 6,
            (N::Hotline, _) => 5,
            (N::JoinTreaty, true) => -10 - stage * 4,
            (N::JoinTreaty, false) => 9,
            (N::Assistance, true) => {
                -34 - if g.member(NuclearAccord::NonProliferation) {
                    12
                } else {
                    0
                } + if g.policy.exports == NuclearExports::Loose {
                    10
                } else {
                    0
                }
            }
            (N::Assistance, false) => 26,
            (N::Guarantee, true) => -20 - if near { 0 } else { 6 },
            (N::Guarantee, false) => {
                let threatened = self
                    .nuclear_bogey(taker)
                    .is_some_and(|b| self.st().opinion(taker, &b) <= -40);
                12 + if threatened { 14 } else { 0 }
            }
        }
    }
    /// What happens on the day the promise is signed.
    pub(in crate::strategy) fn nuclear_article_signed(
        &mut self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &NuclearArticle,
    ) {
        use NuclearArticle as N;
        match article {
            N::Freeze => self.freeze_nuclear_programme(giver),
            N::GiveUp => {
                self.end_nuclear_programme(content, giver, true);
                self.begin_disarmament(content, giver);
            }
            N::NoFirstUse => self.nun_mut(giver).declared = NuclearDoctrine::NoFirstUse,
            N::Inspections => self.nun_mut(giver).policy.inspectors = true,
            N::Hotline => {
                let lines = &mut self.nu_mut().hotlines;
                let line = pair(giver, taker);
                if !lines.contains(&line) {
                    lines.push(line);
                    lines.sort();
                }
            }
            N::JoinTreaty => {
                self.join_nuclear_accord(content, giver, NuclearAccord::NonProliferation)
            }
            N::Assistance => {
                let from = giver.clone();
                if let Some(p) = self.nun_mut(taker).programme.as_mut() {
                    p.help = Some(from);
                }
            }
            N::Guarantee => {
                let list = &mut self.nun_mut(giver).policy.umbrella;
                if !list.contains(taker) {
                    list.push(taker.clone());
                    list.sort();
                }
            }
            N::Limit { .. } | N::Cut | N::NoTests | N::ShieldLimit => {}
        }
    }
    /// True while the giver's own state breaks a nuclear promise.
    pub fn nuclear_promise_broken(
        &self,
        giver: &CountryId,
        treaty: &Treaty,
        article: &NuclearArticle,
    ) -> bool {
        use NuclearArticle as N;
        let n = self.nuclear_nation(giver);
        let working = n.programme.as_ref().is_some_and(|p| !p.frozen);
        match article {
            N::Freeze => working || n.armed(),
            N::GiveUp => working || n.armed() && n.disarming.is_none(),
            N::Limit { cap } => n.total() > *cap,
            N::NoTests => n.last_test.is_some_and(|d| d > treaty.signed),
            N::NoFirstUse => n.doctrine.first() || n.declared.first(),
            N::Inspections => !n.policy.inspectors,
            N::ShieldLimit => n.shield > SHIELD_LIMIT,
            N::JoinTreaty => !n.member(NuclearAccord::NonProliferation),
            N::Cut | N::Hotline | N::Assistance | N::Guarantee => false,
        }
    }
    /// Percent chance a month that one side finds the other cheating.
    pub fn nuclear_verification(&self, observer: &CountryId, giver: &CountryId) -> i32 {
        let looks = self
            .st()
            .statecraft
            .treaties_between(observer, giver)
            .any(|t| {
                t.gives(giver)
                    .contains(&TreatyArticle::Nuclear(NuclearArticle::Inspections))
            });
        (2 + self.coverage(observer, giver) / 8
            + if looks { 25 } else { 0 }
            + if self.nuclear_nation(giver).policy.inspectors {
                6
            } else {
                0
            })
        .clamp(2, 60)
    }
    pub(super) fn check_nuclear_promises(&mut self, content: &Content) {
        let mut caught: Vec<(CountryId, CountryId, u64, NuclearArticle)> = vec![];
        for t in &self.st().statecraft.treaties {
            for giver in [&t.a, &t.b] {
                let observer = t.other(giver);
                for x in t.gives(giver) {
                    let TreatyArticle::Nuclear(x) = x else {
                        continue;
                    };
                    if !self.nuclear_promise_broken(giver, t, x) {
                        continue;
                    }
                    let plain = matches!(x, NuclearArticle::NoTests | NuclearArticle::Inspections);
                    let chance = if plain {
                        100
                    } else {
                        self.nuclear_verification(observer, giver)
                    };
                    if self.roll(&format!("verify:{}:{}:{}", t.id, giver.0, x.kind()), 100) < chance
                    {
                        caught.push((giver.clone(), observer.clone(), t.id, *x));
                    }
                }
            }
        }
        for (giver, observer, id, x) in caught {
            let list = &mut self.st_mut().statecraft.treaties;
            let Some(at) = list.iter().position(|t| t.id == id) else {
                continue;
            };
            list.remove(at);
            self.note_offence(&giver, NuclearOffenceKind::TreatyBreach, 8, Some(&observer));
            self.add_infamy(&giver, 9, "Caught breaking a nuclear treaty");
            self.shift_trust(&observer, &giver, -35);
            self.st_mut().shift_opinion(&observer, &giver, -15);
            self.shift_tension(5);
            let (me, them) = (name(content, &giver), name(content, &observer));
            self.world_news(
                &[&giver, &observer],
                &format!(
                    "{them} catches {me} breaking a nuclear promise: {}. The treaty is dead.",
                    x.text().to_lowercase()
                ),
            );
        }
        self.leak_nuclear_orders(content);
    }
    /// Real orders that differ from the declared doctrine can come out.
    fn leak_nuclear_orders(&mut self, content: &Content) {
        let liars: Vec<CountryId> = self
            .nu()
            .nations
            .iter()
            .filter(|(_, n)| n.armed() && !n.declared.first() && n.doctrine.first())
            .map(|(c, _)| c.clone())
            .collect();
        for id in liars {
            let best = self
                .countries
                .keys()
                .filter(|c| **c != id)
                .map(|c| self.coverage(c, &id))
                .max()
                .unwrap_or(0);
            if self.roll(&format!("nuclear-leak:{}", id.0), 1000) >= 4 + best / 5 {
                continue;
            }
            let real = self.nuclear_nation(&id).doctrine;
            self.nun_mut(&id).declared = real;
            for o in self.countries.keys().cloned().collect::<Vec<_>>() {
                self.shift_trust(&o, &id, -14);
            }
            self.nation_mut(&id).gain_prestige(-4);
            self.shift_tension(4);
            let text = format!(
                "Secret orders leak: {} promised never to strike first, and planned otherwise.",
                name(content, &id)
            );
            self.world_news(&[&id], &text);
        }
    }
    pub(super) fn join_nuclear_accord(
        &mut self,
        content: &Content,
        id: &CountryId,
        accord: NuclearAccord,
    ) {
        let day = self.day;
        let n = self.nun_mut(id);
        n.accords
            .insert(accord, AccordStanding::since(AccordStage::Member, day));
        if accord == NuclearAccord::NonProliferation && !n.armed() {
            n.policy.inspectors = true;
        }
        self.settle_offences(id, NuclearOffenceKind::TreatyBreach);
        self.nation_mut(id).gain_prestige(2);
        self.shift_tension(-2);
        let text = format!(
            "{} joins the {}.",
            name(content, id),
            accord.label().to_lowercase()
        );
        self.world_news(&[id], &text);
    }
    pub(super) fn step_accord_notice(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        for accord in NuclearAccord::ALL {
            if self
                .nuclear_nation(id)
                .standing(*accord)
                .leaving
                .is_none_or(|d| d > day)
            {
                continue;
            }
            self.nun_mut(id)
                .accords
                .insert(*accord, AccordStanding::since(AccordStage::Outside, day));
            self.shift_tension(5);
            let text = format!(
                "{} is no longer bound by the {}.",
                name(content, id),
                accord.label().to_lowercase()
            );
            self.world_news(&[id], &text);
        }
    }
    /// Start taking a whole arsenal apart under inspection.
    pub(in crate::strategy) fn begin_disarmament(&mut self, content: &Content, id: &CountryId) {
        if !self.nuclear_nation(id).armed() || self.nuclear_nation(id).disarming.is_some() {
            return;
        }
        let until = later(self.day, DISARMAMENT_DAYS);
        self.set_nuclear_alert(content, id, NuclearAlert::Calm);
        let n = self.nun_mut(id);
        n.disarming = Some(until);
        n.policy.inspectors = true;
        n.undeclared = false;
        n.works.retain(|w| {
            !matches!(
                w.kind,
                NuclearWorkKind::Build { .. } | NuclearWorkKind::Modernise { .. }
            )
        });
        self.nation_mut(id).gain_prestige(8);
        self.shift_tension(-10);
        let ids: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        for o in &ids {
            self.st_mut().shift_opinion(o, id, 10);
            self.shift_trust(o, id, 6);
        }
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Security),
            -14,
            1095,
            "The weapons are being given up",
        );
        let text = format!(
            "{} will give up its nuclear weapons. Inspectors expect it to take three years.",
            name(content, id)
        );
        self.world_news(&[id], &text);
    }
    /// One month of cuts: a whole arsenal, a treaty's steps or a world conference.
    pub(super) fn step_disarmament(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let n = self.nuclear_nation(id);
        let total = n.total();
        if total == 0 {
            return;
        }
        let gone = if let Some(until) = n.disarming {
            let left = (until.units().saturating_sub(day.units()) / 30) as i32;
            if left == 0 {
                total
            } else {
                (total + left - 1) / left
            }
        } else {
            let cut = self.st().statecraft.treaties.iter().any(|t| {
                t.binds(id)
                    && t.gives(id)
                        .contains(&TreatyArticle::Nuclear(NuclearArticle::Cut))
            });
            let agreed = self
                .nu()
                .conference
                .as_ref()
                .is_some_and(|c| c.until > day && c.members.contains(id));
            // Agreed cuts leave a deterrent; the last weapons go only by renouncing them all.
            let opened: i32 = n.legs.iter().map(|l| l.baseline).sum();
            let keep = (opened / if agreed && !cut { 2 } else { 3 }).max(4);
            let quarter = (day.units() / 30).is_multiple_of(3);
            if quarter && total > keep && (cut || agreed) {
                (total / 40).max(1)
            } else {
                0
            }
        };
        if self
            .nu()
            .conference
            .as_ref()
            .is_some_and(|c| c.until <= day)
        {
            self.nu_mut().conference = None;
        }
        for _ in 0..gone {
            // The most exposed weapons go first.
            let n = self.nun_mut(id);
            let Some(l) = [NuclearLeg::Land, NuclearLeg::Air, NuclearLeg::Sea]
                .into_iter()
                .max_by_key(|l| (n.leg(*l).strength, std::cmp::Reverse(*l)))
            else {
                return;
            };
            let l = &mut n.legs[l as usize];
            l.strength = (l.strength - 1).max(0);
        }
        if !self.nuclear_nation(id).armed() {
            self.disarmed(content, id);
        }
    }
    /// The last weapon is gone.
    pub(super) fn disarmed(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let n = self.nun_mut(id);
        n.disarming = None;
        n.renounced = true;
        n.undeclared = false;
        n.prepared = None;
        n.alert = NuclearAlert::Calm;
        n.alert_since = day;
        n.delegated = false;
        n.legs = Default::default();
        n.policy.umbrella.clear();
        n.policy.hosts.clear();
        for kind in [
            NuclearOffenceKind::Programme,
            NuclearOffenceKind::Test,
            NuclearOffenceKind::TreatyBreach,
        ] {
            self.settle_offences(id, kind);
        }
        self.nu_mut().standoffs.retain(|s| &s.a != id && &s.b != id);
        self.nu_mut().flights.retain(|f| &f.by != id);
        let text = format!("The last nuclear weapon of {} is gone.", name(content, id));
        self.world_news(&[id], &text);
    }
    /// Why the owner of a programme or arsenal would take a bargain.
    pub fn bargain_acceptance(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        bargain: &NuclearBargain,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let n = self.nuclear_nation(to);
        let point = |x| self.nuclear_article_points(content, to, from, &x, true);
        a.add(
            bargain.ask.label(),
            match bargain.ask {
                NuclearAsk::Inspectors => -10,
                NuclearAsk::Freeze => point(NuclearArticle::Freeze),
                NuclearAsk::GiveUp => point(NuclearArticle::GiveUp),
            },
        );
        if bargain.lift {
            let bite = self
                .st()
                .trade
                .case(from, to)
                .map_or(0, |c| c.measures.len() as i32);
            a.add("Your sanctions end", 5 * bite);
        }
        let paid = self.bargain_cash(content, from, to, bargain.aid);
        a.add(
            "Aid",
            (paid * 10_000 / self.gdp(content, to) / 5).min(30) as i32,
        );
        if bargain.guarantee {
            a.add(
                "Your protection",
                self.nuclear_article_points(content, from, to, &NuclearArticle::Guarantee, false),
            );
        }
        let pressed = self.st().trade.against(to).count() as i32;
        a.add("Weariness of sanctions", (4 * pressed).min(16));
        a.add("Trust in your word", self.trust(to, from) / 4);
        a.add("Opinion of you", self.st().opinion(to, from) / 6);
        if n.exposed_programme() {
            a.add("The secret is out anyway", 6);
        }
        a
    }
    pub(super) fn bargain_cash(
        &self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        aid: i32,
    ) -> i64 {
        self.bps(content, from, 6 * aid)
            .min(self.bps(content, to, 60 * aid))
    }
    pub(super) fn strike_nuclear_bargain(
        &mut self,
        content: &Content,
        from: &CountryId,
        to: &CountryId,
        bargain: &NuclearBargain,
    ) {
        if bargain.lift && self.st().trade.case(from, to).is_some() {
            self.lift_sanctions(content, from, to);
        }
        let paid = self.bargain_cash(content, from, to, bargain.aid);
        if paid > 0 {
            let paid = self.strategy_spend(from, Account::External, paid, "Nuclear bargain", false);
            self.strategy_receive(to, paid, "Nuclear bargain");
        }
        let gives = match bargain.ask {
            NuclearAsk::Inspectors => NuclearArticle::Inspections,
            NuclearAsk::Freeze => NuclearArticle::Freeze,
            NuclearAsk::GiveUp => NuclearArticle::GiveUp,
        };
        let mut from_gives = vec![];
        if bargain.guarantee && !self.nuclear_nation(from).policy.umbrella.contains(to) {
            from_gives.push(TreatyArticle::Nuclear(NuclearArticle::Guarantee));
        }
        self.enact_treaty(
            content,
            from,
            to,
            &from_gives,
            &[TreatyArticle::Nuclear(gives)],
            10,
            false,
        );
        self.nun_mut(to).policy.inspectors = true;
        self.settle_offences(to, NuclearOffenceKind::RefusedInspection);
        self.st_mut().shift_opinion(from, to, 12);
        self.nation_mut(from).gain_prestige(5);
        self.shift_tension(-8);
        let (me, them) = (name(content, from), name(content, to));
        self.world_news(
            &[from, to],
            &format!(
                "{me} and {them} strike a nuclear bargain: {}.",
                bargain.ask.label().to_lowercase()
            ),
        );
    }
    /// Inspectors arrive. They find what there is.
    pub(super) fn inspect_nuclear_sites(&mut self, content: &Content, id: &CountryId) {
        self.settle_offences(id, NuclearOffenceKind::RefusedInspection);
        let them = name(content, id);
        let working = self
            .nuclear_nation(id)
            .programme
            .as_ref()
            .is_some_and(|p| !p.frozen);
        if working {
            let ids: Vec<CountryId> = self
                .countries
                .keys()
                .filter(|c| *c != id)
                .cloned()
                .collect();
            for o in &ids {
                self.learn_of_programme(content, o, id, 60);
            }
            self.note_offence(id, NuclearOffenceKind::Programme, 10, None);
            if let Some(p) = self.nun_mut(id).programme.as_mut() {
                p.exposed = true;
            }
            self.world_news(
                &[id],
                &format!("Inspectors in {them} find what they were not meant to see."),
            );
        } else {
            self.world_news(
                &[id],
                &format!("Inspectors in {them} find no forbidden work under way."),
            );
            self.shift_tension(-2);
        }
    }
}
impl NuclearNation {
    pub(super) fn exposed_programme(&self) -> bool {
        self.programme.as_ref().is_some_and(|p| p.exposed || p.open)
    }
}
