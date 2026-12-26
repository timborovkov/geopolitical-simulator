//! What a story's consequences do, how they read, and what a cabinet thinks of them.
use super::super::views::{name, target_name};
use super::*;

/// One consequence as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryTag {
    pub text: String,
    pub icon: &'static str,
    /// Above zero for good news, below for bad.
    pub tone: i32,
}
pub(super) fn plain(kind: EffectKind, amount: i32, days: Option<u32>) -> Effect {
    Effect {
        kind,
        amount,
        days,
        target: None,
    }
}
fn signed(v: i32) -> String {
    if v < 0 {
        format!("−{}", -v)
    } else {
        format!("+{v}")
    }
}
impl World {
    /// Icon and direction of an ordinary effect.
    pub(super) fn effect_tag(&self, content: &Content, id: &CountryId, e: &Effect) -> StoryTag {
        use EffectKind as E;
        let icon = match e.kind {
            E::Approval | E::PublicMood => "smiley",
            E::EliteSupport => "crown",
            E::LegislativeSupport => "gavel",
            E::Administration => "bank",
            E::EnergyCapacity => "lightning",
            E::FoodCapacity => "grains",
            E::Cash | E::Income => "coins",
            E::Influence | E::InfluenceGain => "scroll",
            E::Prestige => "star",
            E::Tension => "fire",
            E::Readiness => "shield",
            E::Army => "jeep",
            E::Navy => "boat",
            E::Air => "airplane",
            E::Opinion => "handshake",
            E::RegionInfluence => "globe",
            E::Combat => "sword",
            E::Procurement | E::Production => "factory",
            E::EnvoyEffect | E::EnvoySlots => "briefcase",
            E::Covert => "detective",
            E::Research => "cpu",
        };
        StoryTag {
            text: with_articles(&self.effect_text(content, id, e)),
            icon,
            tone: if e.kind == E::Tension {
                -e.amount
            } else {
                e.amount
            },
        }
    }
}
impl Fx {
    /// A smaller state that has become a power is won over, not held: the same gesture
    /// moves its opinion of you.
    fn today(self, world: &World) -> Self {
        match self {
            Self::Land(code, share, calm) if world.is_power(code) => {
                let v = if share == 0 { calm } else { share };
                Self::With(code, v.clamp(-30, 30))
            }
            fx => fx,
        }
    }
    /// The line a player reads, or nothing where the effect has no meaning today.
    pub(super) fn tag(self, world: &World, content: &Content, id: &CountryId) -> Option<StoryTag> {
        let elected = world.polity_of(id).regime.competitive();
        let tag = |icon: &'static str, tone: i32, text: String| {
            Some(StoryTag {
                text: with_articles(&text),
                icon,
                tone,
            })
        };
        let who = |code: &str| target_name(content, code);
        match self.today(world) {
            Self::Now(kind, v) => Some(world.effect_tag(content, id, &plain(kind, v, None))),
            Self::For(kind, v, days) => {
                Some(world.effect_tag(content, id, &plain(kind, v, Some(days))))
            }
            Self::With(code, v) if code != id.0 => {
                let whom = if code == "all" {
                    "every government".into()
                } else {
                    who(code)
                };
                tag("handshake", v, format!("{} opinion with {whom}", signed(v)))
            }
            Self::Trust(code, v) if code != id.0 => tag(
                "handshake",
                v,
                format!("{} trust from {}", signed(v), who(code)),
            ),
            Self::With(..) | Self::Trust(..) => None,
            Self::Region(region, v) => Some(world.effect_tag(
                content,
                id,
                &Effect {
                    target: Some(region.into()),
                    ..plain(EffectKind::RegionInfluence, v, None)
                },
            )),
            Self::Land(code, share, calm) => {
                let place = who(code);
                let text = match (share, calm) {
                    (0, c) => format!("{} stability in {place}", signed(c)),
                    (s, 0) => format!("{} influence share in {place}", signed(s)),
                    (s, c) => format!(
                        "{} influence share and {} stability in {place}",
                        signed(s),
                        signed(c)
                    ),
                };
                tag("globe", if share == 0 { calm } else { share }, text)
            }
            Self::Mood(group, v) => tag(
                "users",
                v,
                format!(
                    "{} approval from {}",
                    signed(v),
                    group.label().to_lowercase()
                ),
            ),
            Self::People(folk, v) => {
                let whom = folk.label().to_lowercase();
                tag(
                    "people",
                    v,
                    if v >= 0 {
                        format!("{v}% more of the {whom} turn loyal")
                    } else {
                        format!("{}% more of the {whom} turn radical", -v)
                    },
                )
            }
            Self::Legit(v) => tag("scales", v, format!("{} legitimacy", signed(v))),
            Self::Unrest(v) => tag("fist", -v, format!("{} unrest", signed(v))),
            Self::Loyal(v) if !elected => tag(
                "crown",
                v,
                format!("{} loyalty in the inner circle", signed(v)),
            ),
            Self::Heir(v) if !elected => tag(
                "crown",
                v,
                format!("{} certainty about the succession", signed(v)),
            ),
            Self::Votes(v) if elected => tag(
                "megaphone",
                v,
                format!(
                    "{}{}.{}% of the vote for the governing party",
                    if v < 0 { "−" } else { "+" },
                    v.abs() / 10,
                    v.abs() % 10
                ),
            ),
            Self::Loyal(_) | Self::Heir(_) | Self::Votes(_) => None,
            Self::Infamy(v) => tag("warning", -v, format!("{} infamy", signed(v))),
            Self::Plant(good, v) => tag(
                "factory",
                v,
                format!(
                    "{} level{} of {}",
                    signed(v),
                    if v.abs() == 1 { "" } else { "s" },
                    good.info().industry.to_lowercase()
                ),
            ),
            Self::Science(v) => tag("cpu", v, format!("{} research points", signed(v))),
            Self::Heat(place, v) => tag(
                "fire",
                -v,
                format!("{} heat in the dispute: {}", signed(v), place.label()),
            ),
            Self::Sanction(code) if world.story_may_sanction(code, id) => tag(
                "prohibit",
                -1,
                format!("{} bans arms and technology sales to you", who(code)),
            ),
            Self::Sanction(code) if code != id.0 => {
                tag("handshake", -8, format!("−8 opinion with {}", who(code)))
            }
            Self::Relief(code) if world.story_sanctions(code, id) => {
                tag("handshake", 1, format!("{} lifts its sanctions", who(code)))
            }
            Self::Relief(code) if code != id.0 => {
                tag("handshake", 6, format!("+6 opinion with {}", who(code)))
            }
            Self::Sanction(_) | Self::Relief(_) => None,
        }
    }
    /// What an experienced cabinet of this character would give for it, in rough points.
    pub(super) fn worth(self, eye: &StoryEye) -> i32 {
        match self {
            Self::Now(kind, v) => eye.effect(kind, v, None),
            Self::For(kind, v, days) => eye.effect(kind, v, Some(days)),
            Self::With("all", v) => v * 6 * (90 - eye.bold) / 80,
            Self::With(_, v) | Self::Trust(_, v) => v * (90 - eye.bold) / 60,
            Self::Region(_, v) => v * 3,
            Self::Land(_, share, calm) => share + calm / 3,
            Self::Mood(_, v) => v,
            Self::People(_, v) => v,
            Self::Legit(v) => v * if eye.shaky { 5 } else { 3 },
            Self::Unrest(v) => -v * if eye.shaky { 4 } else { 2 },
            Self::Loyal(v) if eye.closed => v * 3,
            Self::Heir(v) if eye.closed => v,
            Self::Votes(v) if !eye.closed => v / 2,
            Self::Loyal(_) | Self::Heir(_) | Self::Votes(_) => 0,
            Self::Infamy(v) => -v * (110 - eye.bold) / 40,
            Self::Plant(_, v) => v * 6,
            Self::Science(v) => v / 5,
            Self::Heat(_, v) => v * (eye.bold - 45) / 30,
            Self::Sanction(_) => -30,
            Self::Relief(_) => 20,
        }
    }
}
/// How one cabinet looks at the world today.
pub(super) struct StoryEye {
    /// 0 meek to 100 aggressive.
    bold: i32,
    closed: bool,
    shaky: bool,
    poor: bool,
}
impl StoryEye {
    fn effect(&self, kind: EffectKind, v: i32, days: Option<u32>) -> i32 {
        use EffectKind as E;
        // A programme is worth what it brings in the years a cabinet cares about.
        let span = days.map_or(6, |d| (d / 180).clamp(1, 6) as i32);
        let martial = 1 + self.bold / 20;
        match kind {
            E::Approval => v * if self.closed { 2 } else { 4 },
            E::EliteSupport => v * if self.closed { 3 } else { 1 },
            E::LegislativeSupport => v * if self.closed { 1 } else { 2 },
            E::Administration => v * 4,
            E::EnergyCapacity | E::FoodCapacity => v * 3,
            E::Cash => v * if self.poor { 3 } else { 1 },
            E::Influence => v / 2,
            E::Prestige => v * (4 + self.bold / 25) / 2,
            E::Tension => v * (self.bold - 45) / 30,
            E::Readiness => v * martial / 4,
            E::Army | E::Navy | E::Air => v * martial / 2,
            E::Opinion => v,
            E::RegionInfluence => v * 3,
            E::InfluenceGain => v * span / 12,
            E::Income => v * span / if self.poor { 3 } else { 5 },
            E::PublicMood => v * span,
            E::Combat => v * span * martial / 12,
            E::Procurement | E::EnvoyEffect | E::Covert => v * span / 12,
            E::EnvoySlots => v * 20,
            E::Research | E::Production => v * span / 3,
        }
    }
    pub(super) fn price(&self, influence: i32, cash: i32) -> i32 {
        influence / 2 + cash * if self.poor { 3 } else { 1 }
    }
    /// The value of a whole answer: what is certain, and the gamble by its odds.
    pub(super) fn answer(&self, c: &Choice, percent: Option<i32>) -> i32 {
        let sum = |list: &[Fx]| list.iter().map(|f| f.worth(self)).sum::<i32>();
        let mut value = sum(c.sure) - self.price(c.influence, c.cash);
        if let (Some(g), Some(p)) = (&c.gamble, percent) {
            let (good, bad) = (sum(g.good), sum(g.bad));
            value += (good * p + bad * (100 - p)) / 100;
            // The bold enjoy a wager, the careful pay to avoid one.
            value += (good - bad).abs() * (self.bold - 35) / 250;
        }
        value
    }
    pub(super) fn effects(&self, list: &[Effect]) -> i32 {
        list.iter()
            .map(|e| {
                let all = e.target.as_deref() == Some("all");
                self.effect(e.kind, e.amount, e.days) * if all { 5 } else { 1 }
            })
            .sum()
    }
}
impl World {
    pub(super) fn polity_of(&self, id: &CountryId) -> &Polity {
        &self.st().politics.countries[id]
    }
    pub(super) fn story_eye(&self, content: &Content, id: &CountryId) -> StoryEye {
        let p = self.polity_of(id);
        StoryEye {
            bold: self.assertiveness(content, id).clamp(0, 100),
            closed: !p.regime.competitive(),
            shaky: p.legitimacy < 45 || p.unrest >= 40,
            poor: self.cash_reserve(content, id, 150) < 0,
        }
    }
    fn story_sanctions(&self, by: &str, on: &CountryId) -> bool {
        let list = &self.st().trade.sanctions;
        // The player's own sanctions are the player's to lift.
        by != self.player.0 && list.iter().any(|c| c.by.0 == by && &c.target == on)
    }
    fn story_may_sanction(&self, by: &str, on: &CountryId) -> bool {
        let power = CountryId(by.into());
        by != on.0
            && power != self.player
            && !(self.st().trade.sanctions.iter()).any(|c| c.by == power && &c.target == on)
            && !self.st().has_pact(&power, on, Pact::Alliance)
            && self.st().nations[&power].overlord.is_none()
            && self.st().nations[on].overlord.is_none()
    }
    /// Carry out one list of consequences. `echo` is false where many governments answer
    /// the same question at once and only the player's answer should move the world.
    pub(super) fn apply_story(
        &mut self,
        content: &Content,
        id: &CountryId,
        list: &[Fx],
        source: &str,
        echo: bool,
    ) {
        let days = STORY_MEMORY_DAYS;
        for fx in list {
            match fx.today(self) {
                Fx::Now(EffectKind::Tension, _) | Fx::Heat(..) if !echo => {}
                Fx::Now(kind, v) => {
                    self.apply_effects(content, id, &[plain(kind, v, None)], source);
                }
                Fx::For(kind, v, days) => {
                    self.apply_effects(content, id, &[plain(kind, v, Some(days))], source);
                }
                Fx::With(code, v) => {
                    let others: Vec<CountryId> = if code == "all" {
                        self.countries
                            .keys()
                            .filter(|c| *c != id)
                            .cloned()
                            .collect()
                    } else {
                        vec![CountryId(code.into())]
                    };
                    for c in others.iter().filter(|c| *c != id) {
                        self.st_mut().shift_opinion(id, c, v);
                        if code != "all" {
                            self.remember(id, c, source, v);
                        }
                    }
                }
                Fx::Trust(code, v) => self.shift_trust(&CountryId(code.into()), id, v),
                Fx::Region(region, v) => {
                    let e = Effect {
                        target: Some(region.into()),
                        ..plain(EffectKind::RegionInfluence, v, None)
                    };
                    self.apply_effects(content, id, &[e], source);
                }
                Fx::Land(code, share, calm) => {
                    if let Some(m) = self.st_mut().minors.get_mut(code) {
                        m.gain(id, share);
                        m.stability = (m.stability + calm).clamp(5, 95);
                    }
                }
                Fx::Mood(group, v) => {
                    self.group_remember(id, MemoryTopic::Group(group), v, days, source);
                }
                Fx::Legit(v) => {
                    self.group_remember(id, MemoryTopic::Legitimacy, v, days, source);
                }
                Fx::Unrest(v) => self.group_remember(id, MemoryTopic::Unrest, v, days, source),
                Fx::Loyal(v) => {
                    if !self.polity_of(id).regime.competitive() {
                        self.group_remember(id, MemoryTopic::Loyalty, v, days, source);
                    }
                }
                Fx::Heir(v) => {
                    let p = self.st_mut().politics.countries.get_mut(id);
                    let p = p.expect("domestic politics");
                    if !p.regime.competitive() {
                        p.succession = (p.succession + v).clamp(0, 100);
                    }
                }
                Fx::People(folk, v) => {
                    let p = self.st_mut().politics.countries.get_mut(id);
                    let s = &mut p.expect("domestic politics").society.strata[folk as usize];
                    let side = if v >= 0 { &mut s.loyal } else { &mut s.radical };
                    *side = (*side + v.abs()).min(60);
                }
                Fx::Votes(v) => self.shift_votes(id, v),
                Fx::Infamy(v) => self.add_infamy(id, v, source),
                Fx::Plant(good, v) => {
                    self.grant_plants(id, good, v);
                    let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                    let level = &mut n.levels[good.index()];
                    *level = (*level + v).clamp(0, 200);
                }
                Fx::Science(v) => self.grant_research(id, v),
                Fx::Heat(place, v) => {
                    let day = self.day;
                    let list = &mut self.st_mut().statecraft.flashpoints;
                    if let Some(f) = list.iter_mut().find(|f| f.id == place) {
                        f.pressure = (f.pressure + v).clamp(-60, 60);
                        f.notes.push(FlashNote {
                            day,
                            text: format!("{}: {source}.", name(content, id)),
                        });
                        if f.notes.len() > 8 {
                            f.notes.remove(0);
                        }
                    }
                }
                Fx::Sanction(code) => {
                    let by = CountryId(code.into());
                    if self.story_may_sanction(code, id) {
                        let plan = SanctionsPlan {
                            measures: vec![SanctionMeasure::Arms, SanctionMeasure::Technology],
                            ..SanctionsPlan::full(
                                SanctionReason::Hostility,
                                SanctionDemand::MendRelations,
                            )
                        };
                        self.impose_sanctions(content, &by, id, &plan, None);
                    } else if &by != id {
                        self.st_mut().shift_opinion(&by, id, -8);
                    }
                }
                Fx::Relief(code) => {
                    let by = CountryId(code.into());
                    if self.story_sanctions(code, id) {
                        self.lift_sanctions(content, &by, id);
                    } else if &by != id {
                        self.st_mut().shift_opinion(&by, id, 6);
                    }
                }
            }
        }
        self.review_spheres(content);
    }
    /// Move voters between the governing party and everybody else.
    fn shift_votes(&mut self, id: &CountryId, v: i32) {
        let own = self.countries[id].ruling_party.clone();
        let p = self.st_mut().politics.countries.get_mut(id);
        let p = p.expect("domestic politics");
        if !p.regime.competitive() {
            return;
        }
        // Gains come from people who back nobody; the listed parties keep theirs.
        let room = p.unaligned();
        if let Some(party) = p.parties.iter_mut().find(|x| x.id == own) {
            party.support = (party.support + v.min(room)).clamp(0, 1000);
        }
    }
    /// Shake the world market, unless something is already shaking it.
    pub(in crate::strategy) fn story_market(
        &mut self,
        shock: Shock,
        percent: i32,
        region: Option<&str>,
    ) {
        let day = self.day;
        let market = &self.st().industry;
        if !market.events.is_empty() {
            return;
        }
        let from = day.units() + 30 + self.roll("story:market", 31) as u32;
        let length = 210 + self.roll("story:market:length", 240) as u32;
        let supply = shock.touches().iter().any(|(_, s, _)| *s);
        self.st_mut().industry.events.push(MarketEvent {
            shock,
            region: region.filter(|_| supply).map(Into::into),
            strength: percent,
            warned: day,
            starts: CampaignDay::new(from),
            ends: CampaignDay::new(from + length),
        });
        self.world_news(
            &[],
            &format!(
                "Market warning: {} expected around {}. {}",
                shock.label().to_lowercase(),
                spelled(CampaignDay::new(from)),
                shock.advice()
            ),
        );
    }
}
impl World {
    /// A bill as the lines of a quote.
    pub(super) fn story_price(
        &self,
        content: &Content,
        id: &CountryId,
        c: &Choice,
    ) -> (i32, Money) {
        (c.influence, Money(self.bps(content, id, c.cash)))
    }
}
impl World {
    pub(super) fn plain_tag(
        &self,
        content: &Content,
        id: &CountryId,
        kind: EffectKind,
        v: i32,
    ) -> StoryTag {
        self.effect_tag(content, id, &plain(kind, v, None))
    }
}
