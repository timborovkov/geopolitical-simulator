//! Campaigns against regional states, and what holding one costs afterwards.
use super::super::views::{name, target_name};
use super::*;

/// Case a government needs before the world calls a war on a power justified.
pub const JUSTIFIED_WAR: i32 = 40;
/// The same for a campaign against a regional state.
pub const JUSTIFIED_CAMPAIGN: i32 = 30;
pub const CASE_DAYS: u32 = 90;
pub const CASE_VALUE: i32 = 30;
/// Days a prepared case stays convincing.
pub(super) const CASE_LIFE: u32 = 450;
/// Longer than a truce, so a harsh peace is remembered when it lapses.
pub(super) const GRIEVANCE_DAYS: u32 = 1825;
/// A campaign that drags on this long is called off.
pub(super) const LONGEST_CAMPAIGN: u32 = 540;
pub const PROTECTORATE_DAYS: u32 = 180;
pub const PROTECTORATE_RESISTANCE: i32 = 50;
pub const INTEGRATION_RESISTANCE: i32 = 40;
/// Real land borders between the powers and regional states.
const LAND_BORDERS: [(&str, &[&str]); 13] = [
    ("USA", &["CAN", "MEX"]),
    ("GBR", &["IRL"]),
    ("FRA", &["ESP", "BEL", "LUX", "CHE", "ITA"]),
    (
        "DEU",
        &["POL", "CZE", "AUT", "CHE", "LUX", "BEL", "NLD", "DNK"],
    ),
    (
        "RUS",
        &[
            "NOR", "FIN", "EST", "LVA", "LTU", "POL", "BLR", "UKR", "GEO", "AZE", "KAZ", "MNG",
        ],
    ),
    (
        "CHN",
        &[
            "MNG", "KAZ", "KGZ", "TJK", "AFG", "PAK", "NPL", "BTN", "LAO", "VNM",
        ],
    ),
    ("IND", &["PAK", "NPL", "BTN", "BGD"]),
    (
        "BRA",
        &[
            "URY", "ARG", "PRY", "BOL", "PER", "COL", "VEN", "GUY", "SUR",
        ],
    ),
    ("ZAF", &["NAM", "BWA", "ZWE", "MOZ", "SWZ", "LSO"]),
    ("SAU", &["JOR", "IRQ", "KWT", "QAT", "ARE", "OMN", "YEM"]),
    ("IRN", &["IRQ", "TUR", "ARM", "AZE", "TKM", "AFG", "PAK"]),
    ("PRK", &["KOR"]),
    ("MMR", &["BGD", "THA", "LAO"]),
];
/// True when a power can march into a regional state.
pub fn by_land(power: &CountryId, code: &str) -> bool {
    LAND_BORDERS
        .iter()
        .any(|(id, near)| *id == power.0 && near.contains(&code))
        || power_kit(&power.0).is_some_and(|k| k.forces.borders.contains(&code))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Campaign {
    pub id: u64,
    pub actor: CountryId,
    pub target: String,
    pub started: CampaignDay,
    pub pace: CampaignPace,
    /// 100 is victory, −40 is collapse.
    pub progress: i32,
    pub justified: bool,
    pub losses: i64,
    /// Last week's movement and what drove it.
    pub last: i32,
    pub reasons: Vec<(String, i32)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Holding {
    pub owner: CountryId,
    pub since: CampaignDay,
    pub annexed: bool,
    pub garrison: Garrison,
    pub weight: i32,
    pub resistance: i32,
    /// Bitterness left by the campaign itself; fades slowly.
    pub bitterness: i32,
    pub integrating: bool,
    pub integration: i32,
    /// Recognised in a peace settlement.
    #[serde(default)]
    pub recognised: bool,
    /// Joined by treaty and vote, not by force.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub voluntary: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Case {
    pub actor: CountryId,
    pub target: String,
    pub ready: CampaignDay,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Grievance {
    pub holder: CountryId,
    pub against: CountryId,
    pub amount: i32,
    pub reason: String,
    pub until: CampaignDay,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CampaignForecast {
    pub force: i32,
    pub garrison: i32,
    /// Chance in percent of gaining ground in a given week.
    pub odds: i32,
    /// Expected length in weeks, when victory is likely at all.
    pub weeks: Option<i32>,
    pub reasons: Vec<(String, i32)>,
    /// Formations the staff would send.
    pub formations: Vec<u32>,
    pub pretext: Vec<(String, i32)>,
    pub justified: bool,
    pub infamy: i32,
    /// Resistance to expect with a light, standard and heavy garrison.
    pub resistance: [i32; 3],
    /// Army strength those garrisons tie down.
    pub garrisons: [i32; 3],
}
impl CampaignPace {
    pub fn about(self) -> &'static str {
        match self {
            Self::Cautious => "Slower and 40% fewer losses. Leaves less bitterness.",
            Self::Steady => "An ordinary advance.",
            Self::Storm => "40% faster, far heavier losses, and the country will remember it.",
        }
    }
    pub(super) fn speed(self) -> i32 {
        match self {
            Self::Cautious => 70,
            Self::Steady => 100,
            Self::Storm => 140,
        }
    }
}
impl Garrison {
    /// Army strength tied down in a state of this weight.
    pub fn points(self, weight: i32) -> i32 {
        match self {
            Self::Light => (weight + 2) / 3,
            Self::Standard => weight * 2 / 3 + 1,
            Self::Heavy => weight * 3 / 2 + 1,
        }
    }
    pub(super) fn calm(self) -> i32 {
        match self {
            Self::Light => 5,
            Self::Standard => 20,
            Self::Heavy => 38,
        }
    }
}
impl Holding {
    pub fn garrison_points(&self) -> i32 {
        if self.voluntary {
            return 0;
        }
        self.garrison.points(self.weight)
    }
}

impl World {
    /// Opening bitterness of an occupied population, before any garrison.
    pub(super) fn defiance(&self, content: &Content, owner: &CountryId, code: &str) -> i32 {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let Some(d) = rules.minor(code) else {
            return 50;
        };
        let ties = d.leanings.get(owner).copied().unwrap_or(0);
        (52 + d.weight * 3
            + if d.stability < 35 {
                12
            } else {
                d.stability / 8
            }
            - ties / 3)
            .clamp(30, 95)
    }
    /// Reasons a government could give for using force, with their weight.
    pub fn pretext(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &str,
    ) -> Vec<(String, i32)> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return vec![];
        };
        let mut found: Vec<(String, i32)> = vec![];
        let mut add = |label: String, v: i32| {
            if v > 0 {
                found.push((label, v));
            }
        };
        let other = CountryId(target.into());
        if state.nations.contains_key(&other) {
            // Named grounds first; the best counts in full, the others by half.
            let grounds = self.war_grounds(content, actor, &other);
            for (g, v) in grounds.iter().zip(Self::ground_weights(&grounds)) {
                add(g.title.clone(), v);
            }
            add(
                "Open hostility".into(),
                (-state.opinion(actor, &other)).max(0) / 2,
            );
            if state.has_pact(actor, &other, Pact::Sanctions) {
                add("A sanctions dispute".into(), 10);
            }
            if rules.adjacent(actor, &other) {
                add("A disputed border".into(), 8);
            }
            for g in state
                .theatre
                .grievances
                .iter()
                .filter(|g| &g.holder == actor && g.against == other)
            {
                add(g.reason.clone(), g.amount);
            }
            for (label, v) in self.face_pretext(actor, target) {
                add(label, v);
            }
        } else if let (Some(minor), Some(d)) = (state.minors.get(target), rules.minor(target)) {
            if state
                .theatre
                .cases
                .iter()
                .any(|c| &c.actor == actor && c.target == target && c.ready <= self.day)
            {
                add("Your prepared case".into(), CASE_VALUE);
            }
            if minor.stability < 30 {
                add("A failing state".into(), 18);
            }
            if minor
                .sphere
                .as_ref()
                .is_some_and(|s| s != actor && state.opinion(actor, s) <= -40)
            {
                add("An outpost of your rival".into(), 18);
            }
            if by_land(actor, target) && minor.stability < 45 {
                add("Trouble on your border".into(), 14);
            }
            if d.leanings.get(actor).is_some_and(|v| *v >= 30) && minor.sphere.is_none() {
                add("Old obligations".into(), 10);
            }
            if state.tension >= 45 {
                add("A frightened world".into(), 6);
            }
        }
        found
    }
    pub fn pretext_total(&self, content: &Content, actor: &CountryId, target: &str) -> i32 {
        self.pretext(content, actor, target)
            .iter()
            .map(|(_, v)| v)
            .sum()
    }
    pub(crate) fn hold_grievance(
        &mut self,
        holder: &CountryId,
        against: &CountryId,
        amount: i32,
        reason: String,
    ) {
        if holder == against {
            return;
        }
        let until = CampaignDay::new(self.day.units() + GRIEVANCE_DAYS);
        let list = &mut self.th_mut().grievances;
        list.retain(|g| &g.holder != holder || &g.against != against || g.reason != reason);
        list.push(Grievance {
            holder: holder.clone(),
            against: against.clone(),
            amount,
            reason,
            until,
        });
    }
    /// The ground a campaign is fought over, in the terms formations understand.
    pub(super) fn campaign_ground(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
        id: u64,
    ) -> Front {
        let near = by_land(actor, code);
        let region = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or("", |m| m.region.as_str());
        let terrain = match region {
            "middle_east" | "north_africa" => Terrain::Desert,
            "southeast_asia" | "africa" | "latin_america" | "caribbean" => Terrain::Jungle,
            "south_asia" => Terrain::Mountains,
            "eurasia" => Terrain::Steppe,
            _ => Terrain::Plains,
        };
        Front {
            id,
            war: 0,
            kind: if near {
                FrontKind::Land
            } else {
                FrontKind::Landing
            },
            name: target_name(content, code),
            sides: [actor.clone(), actor.clone()],
            place: code.into(),
            primary: false,
            terrain,
            progress: 0,
            orders: [None, None],
            planning: [0, 0],
            actions: vec![],
        }
    }
    pub(super) fn expedition(
        &self,
        ground: &Front,
        pick: &dyn Fn(&Formation) -> bool,
    ) -> (i32, Vec<(String, i32)>, [i32; 3]) {
        let id = &ground.sides[0];
        let m = self.muster_of(id, ground, true, pick);
        let [army, navy, sky] = m.fit;
        let base = if ground.kind == FrontKind::Land {
            army * 10 + sky * 7 + navy * 2
        } else {
            (army * 10).min(navy * 12) + sky * 6 + navy * 4
        };
        let n = self.nation(id);
        let command = self.command_of(id);
        let stores = -(200 - command.equipment - command.fuel) / 6;
        let mut factors = vec![
            ("Readiness".to_string(), n.readiness.max(20) - 100),
            (
                "Fighting quality".into(),
                n.modifier(EffectKind::Combat).max(-50),
            ),
            ("War exhaustion".into(), -(n.exhaustion / 3)),
            ("Doctrine".into(), command.taught(0)),
            ("Stores".into(), stores),
            ("Terrain".into(), -ground.terrain.penalty() / 2),
        ];
        let mut raw = base / 10;
        for (_, v) in &factors {
            raw = raw * i64::from(100 + v) / 100;
        }
        factors.push(("Troops for the ground".into(), m.suit as i32 - 100));
        factors.push(("Commanders".into(), m.command as i32 - 100));
        factors.retain(|(_, v)| *v != 0);
        ((raw / 1000).max(1) as i32, factors, m.points)
    }
    /// What a regional state can put in the way of an invader.
    pub fn garrison_strength(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> (i32, Vec<(String, i32)>) {
        let state = self.st();
        let weight = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or(1, |m| m.weight);
        let Some(minor) = state.minors.get(code) else {
            return (1, vec![]);
        };
        let mut factors = vec![("Will to resist".to_string(), minor.stability / 2 - 35)];
        if let Some(patron) = minor.sphere.as_ref().filter(|p| *p != actor) {
            factors.push((format!("Arms from {}", name(content, patron)), 35));
        }
        if let Some(g) = self.guarantor_of(code).find(|g| &g.guarantor != actor) {
            let who = name(content, &g.guarantor);
            factors.push((format!("Guaranteed by {who}"), 25));
        }
        if let Some((who, _)) = self.org_guardian(code, actor) {
            factors.push((format!("Allied to {}", name(content, &who)), 40));
        }
        let mut raw = 25 + weight * 26;
        for (_, v) in &factors {
            raw = raw * (100 + v) / 100;
        }
        factors.retain(|(_, v)| *v != 0);
        (raw.max(1), factors)
    }
    /// Formations the staff would commit: the best suited, until the odds are good.
    pub(super) fn expedition_plan(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> Vec<u32> {
        let ground = self.campaign_ground(content, actor, code, 0);
        let (garrison, _) = self.garrison_strength(content, actor, code);
        let command = self.command_of(actor);
        let mut chosen: Vec<u32> = vec![];
        let candidates = |branch: Branch| {
            let mut list: Vec<&Formation> = command
                .formations
                .iter()
                .filter(|f| f.post.is_none() && f.kind.branch() == branch)
                .collect();
            list.sort_by_key(|f| (-f.kind.suit(ground.kind, ground.terrain, true), f.id));
            list
        };
        let by_sea = ground.kind != FrontKind::Land;
        for (branch, first) in [
            (Branch::Army, true),
            (Branch::Navy, by_sea),
            (Branch::Air, true),
            (Branch::Army, false),
            (Branch::Navy, false),
        ] {
            for f in candidates(branch) {
                if chosen.contains(&f.id) {
                    continue;
                }
                let (force, _, _) = self.expedition(&ground, &|x| chosen.contains(&x.id));
                if !first && force >= garrison * 2 {
                    break;
                }
                chosen.push(f.id);
                if first {
                    break;
                }
            }
        }
        chosen
    }
    pub fn campaign_forecast(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> Option<CampaignForecast> {
        let state = self.strategy.as_ref()?;
        let weight = content.strategy.as_ref()?.minor(code)?.weight;
        state.nations.get(actor)?;
        let formations = self.expedition_plan(content, actor, code);
        let ground = self.campaign_ground(content, actor, code, 0);
        let (force, mut reasons, _) = self.expedition(&ground, &|f| formations.contains(&f.id));
        let (garrison, resists) = self.garrison_strength(content, actor, code);
        reasons.extend(resists.into_iter().map(|(l, v)| (l, -v)));
        let ratio = edge(force, garrison);
        let pace = weekly_gain(ratio, CampaignPace::Steady);
        let pretext = self.pretext(content, actor, code);
        let justified = pretext.iter().map(|(_, v)| v).sum::<i32>() >= JUSTIFIED_CAMPAIGN;
        let defiance = self.defiance(content, actor, code);
        Some(CampaignForecast {
            force,
            garrison,
            odds: ((ratio + CAMPAIGN_LUCK) * 100 / (2 * CAMPAIGN_LUCK + 1)).clamp(2, 98),
            weeks: (pace > 0).then(|| (100 + pace - 1) / pace),
            reasons,
            formations,
            pretext,
            justified,
            infamy: invasion_infamy(weight, justified),
            resistance: [0, 1, 2].map(|i| (defiance - Garrison::ALL[i].calm()).clamp(0, 100)),
            garrisons: [0, 1, 2].map(|i| Garrison::ALL[i].points(weight)),
        })
    }
    pub(crate) fn begin_campaign(&mut self, content: &Content, actor: &CountryId, code: &str) {
        let Some(forecast) = self.campaign_forecast(content, actor, code) else {
            return;
        };
        let day = self.day;
        let state = self.st_mut();
        let id = state.allocate();
        state.interventions.retain(|i| i.target != code);
        let patron = state.minors[code].sphere.clone().filter(|p| p != actor);
        state.theatre.campaigns.push(Campaign {
            id,
            actor: actor.clone(),
            target: code.into(),
            started: day,
            pace: CampaignPace::Steady,
            progress: 0,
            justified: forecast.justified,
            losses: 0,
            last: 0,
            reasons: vec![],
        });
        for f in &mut self.command_mut(actor).formations {
            if forecast.formations.contains(&f.id) {
                f.post = Some(id);
                f.pinned = false;
            }
        }
        let (me, place) = (name(content, actor), target_name(content, code));
        let title = format!("Invasion of {place}");
        self.theatre_infamy(actor, forecast.infamy, &title);
        let weight = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or(1, |m| m.weight);
        let shock = invasion_alarm(weight, forecast.justified);
        self.raise_alarm(content, actor, code, shock, &title);
        self.tire(actor, if forecast.justified { 10 } else { 20 });
        let concerned: Vec<CountryId> = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map(|m| {
                m.leanings
                    .iter()
                    .filter(|(c, v)| **v >= 20 && *c != actor)
                    .map(|(c, _)| c.clone())
                    .collect()
            })
            .unwrap_or_default();
        for other in concerned.iter().filter(|c| Some(*c) != patron.as_ref()) {
            self.st_mut().shift_opinion(actor, other, -12);
            self.hold_grievance(other, actor, 15, format!("The invasion of {place}"));
        }
        if let Some(patron) = &patron {
            self.st_mut().shift_opinion(actor, patron, -40);
            self.add_ground(
                content,
                patron,
                actor,
                GroundKind::Liberation,
                Some(code),
                45,
            );
        }
        let player = self.player.clone();
        let line = format!(
            "{me} invades {place}{}.",
            if forecast.justified {
                ""
            } else {
                " without a convincing reason"
            }
        );
        self.event(actor, actor == &player, line.clone());
        if actor != &player {
            let ours = patron.as_ref() == Some(&player);
            self.event(&player, ours, format!("World news: {line}"));
        }
    }
    /// A government that starts fights finds the next one harder to sell.
    pub(crate) fn tire(&mut self, id: &CountryId, by: i32) {
        let command = self.command_mut(id);
        command.weariness = (command.weariness + by).clamp(0, 100);
    }
    pub(super) fn step_campaigns(&mut self, content: &Content) {
        self.post_formations();
        let due: Vec<u64> = self
            .th()
            .campaigns
            .iter()
            .filter(|c| {
                let age = self.day.units() - c.started.units();
                age > 0 && age.is_multiple_of(7)
            })
            .map(|c| c.id)
            .collect();
        for id in due {
            self.campaign_week(content, id);
        }
    }
    pub(super) fn campaign_week(&mut self, content: &Content, id: u64) {
        let Some(c) = self.th().campaign(id).cloned() else {
            return;
        };
        let ground = self.campaign_ground(content, &c.actor, &c.target, id);
        let (force, mut reasons, points) = self.expedition(&ground, &|f| f.post == Some(id));
        let (garrison, resists) = self.garrison_strength(content, &c.actor, &c.target);
        let luck = self.roll(&format!("campaign:{id}"), 2 * CAMPAIGN_LUCK + 1) - CAMPAIGN_LUCK;
        let gain = weekly_gain(edge(force, garrison) + luck, c.pace);
        reasons.extend(resists.into_iter().map(|(l, v)| (l, -v)));
        reasons.sort_by_key(|(l, v)| (-v.abs(), l.clone()));
        reasons.truncate(4);
        let weight: i64 = match c.pace {
            CampaignPace::Cautious => 60,
            CampaignPace::Steady => 100,
            CampaignPace::Storm => 180,
        };
        let total = i64::from(force + garrison);
        let mut losses = 0;
        for (slot, (branch, permille)) in [(Branch::Army, 14), (Branch::Navy, 2), (Branch::Air, 6)]
            .into_iter()
            .enumerate()
        {
            let milli =
                i64::from(points[slot]) * permille * weight / 100 * i64::from(garrison) / total;
            let draw = i64::from(self.roll(&format!("campaign-loss:{id}:{branch:?}"), 1000));
            let lost = milli / 1000 + i64::from(draw < milli % 1000);
            let force = self.nation_mut(&c.actor).force_mut(branch);
            *force = (*force - lost as i32).max(0);
            losses += milli * if branch == Branch::Army { 9 } else { 2 } / 8;
        }
        let command = self.command_mut(&c.actor);
        command.equipment = (command.equipment - 2).max(0);
        command.fuel = (command.fuel - 2).max(0);
        for f in command.formations.iter_mut().filter(|f| f.post == Some(id)) {
            f.organisation = (f.organisation - 4).max(5);
            f.commander.experience = (f.commander.experience + 1).min(100);
        }
        let n = self.nation_mut(&c.actor);
        n.exhaustion = (n.exhaustion + 1).min(100);
        let live = self
            .th_mut()
            .campaigns
            .iter_mut()
            .find(|x| x.id == id)
            .expect("campaign");
        live.progress = (live.progress + gain).clamp(-100, 100);
        live.losses += losses;
        live.last = gain;
        live.reasons = reasons;
        let progress = live.progress;
        let age = self.day.units() - c.started.units();
        let place = target_name(content, &c.target);
        if c.actor == self.player {
            self.event(
                &c.actor,
                false,
                format!("Campaign in {place}: {gain:+}, now {progress}%."),
            );
        }
        if progress >= 100 {
            self.th_mut().campaigns.retain(|x| x.id != id);
            let bitterness = match c.pace {
                CampaignPace::Cautious => 0,
                CampaignPace::Steady => 8,
                CampaignPace::Storm => 20,
            } + if c.justified { 0 } else { 6 };
            self.occupy(content, &c.actor, &c.target, bitterness);
            self.nation_mut(&c.actor).gain_prestige(4);
            self.world_news(
                &[&c.actor],
                &format!("{} occupies {place}.", name(content, &c.actor)),
            );
        } else if progress <= -40 || age >= LONGEST_CAMPAIGN {
            self.end_campaign(content, id, true);
        }
        self.post_formations();
    }
    /// Withdraw, or collapse; either way the state stays free.
    pub(crate) fn end_campaign(&mut self, content: &Content, id: u64, collapsed: bool) {
        let Some(c) = self.th().campaign(id).cloned() else {
            return;
        };
        self.th_mut().campaigns.retain(|x| x.id != id);
        let (me, place) = (name(content, &c.actor), target_name(content, &c.target));
        self.nation_mut(&c.actor)
            .gain_prestige(if collapsed { -14 } else { -6 });
        if let Some(m) = self.st_mut().minors.get_mut(&c.target) {
            m.influence.remove(&c.actor);
            if m.sphere.as_ref() == Some(&c.actor) {
                m.sphere = None;
            }
        }
        self.world_news(
            &[&c.actor],
            &if collapsed {
                format!("The campaign in {place} collapses; {me} pulls out.")
            } else {
                format!("{me} withdraws from {place}.")
            },
        );
        self.post_formations();
    }
    pub(crate) fn occupy(
        &mut self,
        content: &Content,
        owner: &CountryId,
        code: &str,
        bitterness: i32,
    ) {
        let weight = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code))
            .map_or(1, |m| m.weight);
        let resistance = (self.defiance(content, owner, code) + bitterness - 20).clamp(0, 90);
        let since = self.day;
        self.th_mut().campaigns.retain(|c| c.target != code);
        self.th_mut().holdings.insert(
            code.into(),
            Holding {
                owner: owner.clone(),
                since,
                annexed: false,
                garrison: Garrison::Standard,
                weight,
                resistance,
                bitterness,
                integrating: false,
                integration: 0,
                recognised: false,
                voluntary: false,
            },
        );
        if let Some(m) = self.st_mut().minors.get_mut(code) {
            m.stability = (m.stability - 15).max(5);
        }
        self.keep_holdings();
        self.territory_accounts(content, owner);
    }
    pub(crate) fn prepare_case(&mut self, content: &Content, actor: &CountryId, target: &str) {
        let day = self.day.units();
        self.th_mut()
            .cases
            .retain(|c| &c.actor != actor || c.target != target);
        self.th_mut().cases.push(Case {
            actor: actor.clone(),
            target: target.into(),
            ready: CampaignDay::new(day + CASE_DAYS),
            expires: CampaignDay::new(day + CASE_LIFE),
        });
        let place = target_name(content, target);
        self.event(
            actor,
            false,
            format!("Lawyers and envoys begin building the case against {place}."),
        );
        let major = CountryId(target.into());
        if self.st().nations.contains_key(&major) {
            self.st_mut().shift_opinion(actor, &major, -8);
            let own = major == self.player;
            let me = name(content, actor);
            self.event(
                &major,
                own,
                format!("{me} is preparing the public for a confrontation with you."),
            );
        }
        self.shift_tension(1);
    }
}
pub(crate) const CAMPAIGN_LUCK: i32 = 24;
pub(super) fn weekly_gain(margin: i32, pace: CampaignPace) -> i32 {
    (margin * pace.speed() / 100 / 6).clamp(-10, 16)
}
pub(crate) fn invasion_infamy(weight: i32, justified: bool) -> i32 {
    if justified {
        8 + weight
    } else {
        17 + weight * 5 / 2
    }
}
pub fn annexation_infamy(weight: i32) -> i32 {
    22 + weight * 4
}
