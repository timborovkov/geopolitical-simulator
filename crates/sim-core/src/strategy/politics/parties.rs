//! Parties as organisations: support, factions, money, chairs, splits and newcomers.
//!
//! Every party chair and faction leader is invented. Support is measured in tenths of
//! a percent of the national vote; the rest of the country backs somebody else.
use super::party_data::{NEW_NAMES, profile_of};
use super::views::{lower, total};
use super::*;

political_enum!(
    /// The three wings every ruling organisation argues with.
    Wing { Reform => "Reformers", Centre => "Pragmatists", OldGuard => "Old guard" }
);
/// Most parties one country can follow at a time.
pub const MAX_PARTIES: usize = 8;
/// Points of campaign money a party can hold.
pub const MAX_FUNDS: i32 = 200;
pub const CONGRESS_REST_DAYS: u32 = 730;
/// Days a party chair has to answer a challenge.
pub const CHAIR_CONTEST_DAYS: u32 = 45;
pub const MAX_PLEDGES: usize = 3;
/// Days a government has to deliver what its party promised.
pub const PLEDGE_DAYS: u32 = 1095;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Party {
    pub id: PartyId,
    pub name: String,
    /// Invented head of the organisation, separate from any officeholder.
    pub chair: String,
    pub chair_since: CampaignDay,
    /// How voters rate the chair, 0 to 100.
    pub appeal: i32,
    /// -100 left to 100 right on the economy.
    pub economy: i32,
    /// -100 liberal to 100 traditional.
    pub society: i32,
    /// Interest groups the party speaks for.
    pub speaks_for: Vec<GroupKind>,
    /// Tenths of a percent who would vote for it today.
    pub support: i32,
    /// Tenths of a percent it returns to when nothing happens.
    pub base: i32,
    pub cohesion: i32,
    pub organisation: i32,
    /// Points of campaign money.
    pub funds: i32,
    /// In `Wing::ALL` order; weights add up to 100.
    pub factions: Vec<Faction>,
    pub pledges: Vec<Pledge>,
    pub founded: CampaignDay,
    /// Months in a row without seats and support worth the name.
    pub fading: i32,
    /// Colour picked by a founder, from `PARTY_COLORS`.
    pub color: Option<u8>,
    pub standing: PartyStanding,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Faction {
    pub wing: Wing,
    pub leader: String,
    pub weight: i32,
    pub mood: i32,
    /// The law this wing wants from its own government.
    pub wants: Statute,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pledge {
    pub law: Statute,
    pub made: CampaignDay,
    /// Set when the party takes office; `None` while it only campaigns.
    pub due: Option<CampaignDay>,
}
/// Somebody inside the governing party wants the chair.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChairContest {
    pub wing: Wing,
    pub challenger: String,
    pub deadline: CampaignDay,
    pub fighting: bool,
}
political_enum!(
    ChairAnswer { Fight => "Fight the vote", Deal => "Offer a deal", StandDown => "Stand down" }
);

impl Party {
    pub fn faction(&self, wing: Wing) -> &Faction {
        &self.factions[wing as usize]
    }
    /// How close two parties are, from 0 to 100.
    pub fn closeness(&self, other: &Self) -> i32 {
        100 - ((self.economy - other.economy).abs() + (self.society - other.society).abs()) / 2
    }
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        let percent = |v: i32| (0..=100).contains(&v);
        !self.name.is_empty()
            && !self.chair.is_empty()
            && self.chair_since <= day
            && self.founded <= day
            && [self.appeal, self.cohesion, self.organisation]
                .into_iter()
                .all(percent)
            && (-100..=100).contains(&self.economy)
            && (-100..=100).contains(&self.society)
            && (0..=1000).contains(&self.support)
            && (0..=1000).contains(&self.base)
            && (0..=MAX_FUNDS).contains(&self.funds)
            && self.fading >= 0
            && self
                .color
                .is_none_or(|c| usize::from(c) < PARTY_COLORS.len())
            && self.pledges.len() <= MAX_PLEDGES
            && self.factions.len() == Wing::ALL.len()
            && self.factions.iter().map(|f| f.weight).sum::<i32>() == 100
            && self.factions.iter().zip(Wing::ALL).all(|(f, w)| {
                f.wing == *w && percent(f.weight) && percent(f.mood) && !f.leader.is_empty()
            })
    }
}
/// What a wing is called under each system of rule.
pub fn wing_name(regime: &Regime, wing: Wing) -> &'static str {
    let names = match regime {
        Regime::SingleParty => ["Reform cadres", "Technocrats", "Party veterans"],
        Regime::AbsoluteMonarchy => ["Younger princes", "Court officials", "Senior princes"],
        Regime::Theocracy => [
            "Reform-minded clerics",
            "Pragmatists",
            "Seminary conservatives",
        ],
        Regime::Military => [
            "Staff officers",
            "Field commanders",
            "Intelligence directorate",
        ],
        Regime::Personalist => ["Party apparatus", "Family circle", "Guard command"],
        _ => ["Progressive wing", "Moderates", "Old guard"],
    };
    names[wing as usize]
}
/// What the ruling organisation is called: a party, a family, a council.
pub fn circle_name(regime: &Regime) -> &'static str {
    match regime {
        Regime::SingleParty => "Central committee",
        Regime::AbsoluteMonarchy => "Family council",
        Regime::Theocracy => "Clerical council",
        Regime::Military => "Junta",
        Regime::Personalist => "Inner circle",
        _ => "Party",
    }
}
pub(super) fn invented(id: &CountryId, key: &str) -> String {
    let h = crate::stable_hash(format!("figure:{}:{key}", id.0).as_bytes());
    let h = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    engine::invented_name(id, (h >> 40) as usize, (h >> 48) as usize)
}
/// The law a wing would most like to add to the book.
pub(super) fn wing_wish(
    p: &Polity,
    culture: &PoliticalCulture,
    speaks_for: &[GroupKind],
    wing: Wing,
    turn: u32,
    taken: &[Statute],
) -> Statute {
    let taste = |s: Statute| {
        let d = s.definition();
        let now = p.law(d.category).definition();
        let groups: i32 = speaks_for
            .iter()
            .map(|g| (culture.opinion(*g, d.law) - culture.opinion(*g, now.law)) / 10)
            .sum::<i32>()
            / speaks_for.len().max(1) as i32;
        let lean = match wing {
            Wing::Reform => 4 * (d.legitimacy - now.legitimacy) + 3 * (now.order - d.order),
            Wing::Centre => 0,
            Wing::OldGuard => 3 * (d.order - now.order),
        };
        let h = crate::stable_hash(format!("wish:{}:{}:{turn}", s.label(), wing as u8).as_bytes());
        groups + lean + ((h >> 21) % 14) as i32
    };
    Statute::ALL
        .iter()
        .copied()
        .filter(|s| {
            s.category() != LawCategory::Rule
                && !taken.contains(s)
                && p.law(s.category()) != *s
                && p.law_open(*s).is_ok()
                && s.has_a_public(&p.regime, p.legitimacy)
        })
        .max_by_key(|s| (taste(*s), std::cmp::Reverse(*s)))
        .unwrap_or(Statute::OpenRecords)
}
fn factions(id: &CountryId, party: &str, p: &Polity, speaks_for: &[GroupKind]) -> Vec<Faction> {
    let weights = [30, 42, 28];
    let culture = opening_culture(id, &p.regime);
    let mut taken: Vec<Statute> = vec![];
    Wing::ALL
        .iter()
        .map(|w| {
            let wants = wing_wish(p, &culture, speaks_for, *w, 0, &taken);
            taken.push(wants);
            Faction {
                wing: *w,
                leader: invented(id, &format!("{party}:{}", w.label())),
                weight: weights[*w as usize],
                mood: 56,
                wants,
            }
        })
        .collect()
}
pub(super) fn opening_parties(d: &CountryDefinition, p: &Polity, day: CampaignDay) -> Vec<Party> {
    d.parties
        .iter()
        .map(|x| {
            let known = profile_of(&x.id.0);
            let bloc = party_bloc(&x.id.0);
            let speaks_for = if bloc.is_empty() {
                p.coalition.clone()
            } else {
                bloc.to_vec()
            };
            Party {
                id: x.id.clone(),
                name: x.name.clone(),
                chair: invented(&d.id, &format!("{}:chair", x.id.0)),
                chair_since: day,
                appeal: 50,
                economy: known.economy,
                society: known.society,
                support: known.base,
                base: known.base,
                cohesion: 62,
                organisation: 45 + (known.base / 40).min(20),
                funds: 40 + known.base / 10,
                factions: factions(&d.id, &x.id.0, p, &speaks_for),
                speaks_for,
                pledges: vec![],
                founded: day,
                fading: 0,
                color: None,
                standing: if d.regime.competitive() || x.id == d.ruling_party {
                    PartyStanding::Open
                } else {
                    PartyStanding::Loyal
                },
            }
        })
        .collect()
}
impl Polity {
    pub fn party(&self, id: &PartyId) -> Option<&Party> {
        self.parties.iter().find(|p| &p.id == id)
    }
    pub(super) fn party_mut(&mut self, id: &PartyId) -> Option<&mut Party> {
        self.parties.iter_mut().find(|p| &p.id == id)
    }
    /// Tenths of a percent who back nobody on the list.
    pub fn unaligned(&self) -> i32 {
        (1000 - self.parties.iter().map(|p| p.support).sum::<i32>()).max(0)
    }
}
impl World {
    pub(super) fn party_groups(&self, id: &CountryId, party: &PartyId) -> Vec<GroupKind> {
        self.polity(id)
            .party(party)
            .map_or_else(Vec::new, |x| x.speaks_for.clone())
    }
    /// The organisation the government rests on.
    pub fn own_party(&self, id: &CountryId) -> Option<&Party> {
        self.politics_of(id)?
            .party(&self.countries.get(id)?.ruling_party)
    }
    pub(super) fn own_party_mut(&mut self, id: &CountryId) -> &mut Party {
        let party = self.countries[id].ruling_party.clone();
        self.polity_mut(id)
            .party_mut(&party)
            .expect("governing party")
    }
    /// Money a party can spend, as text; one point is a sliver of national output.
    pub fn campaign_money(&self, content: &Content, id: &CountryId, points: i32) -> String {
        let gdp = self.gdp(content, id);
        // Thousands of dollars, so that small economies do not round to nothing.
        let k = gdp * i64::from(points) / 2_000;
        if k >= 1_000 {
            money_text(k / 1_000)
        } else {
            format!("${k}k")
        }
    }
    /// Why the party holds together, or does not.
    pub fn cohesion_reasons(&self, id: &CountryId, party: &PartyId) -> Reasons {
        let p = self.polity(id);
        let Some(party) = p.party(party) else {
            return vec![];
        };
        let mut t: Reasons = vec![("Shared purpose".into(), 30)];
        let mood: i32 = party
            .factions
            .iter()
            .map(|f| f.weight * f.mood)
            .sum::<i32>()
            / 100;
        t.push(("Mood of the wings".into(), (mood - 20) * 3 / 4));
        let gap = {
            let moods = party.factions.iter().map(|f| f.mood);
            moods.clone().max().unwrap_or(0) - moods.min().unwrap_or(0)
        };
        t.push(("Quarrels between wings".into(), -(gap - 15).max(0) / 2));
        t.push(("Standing of the chair".into(), (party.appeal - 50) / 4));
        if self.countries[id].ruling_party == party.id && p.regime.competitive() {
            let years = self.years_in_power(id);
            t.push(("Long years in office".into(), -(years * 2).min(18)));
        }
        if party.support + 60 < party.base {
            t.push(("Falling support".into(), -8));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    /// Whole years the present party has led the government.
    pub fn years_in_power(&self, id: &CountryId) -> i32 {
        self.politics_of(id).map_or(0, |p| {
            (self.day.units() - p.elections.in_power_since.units()) as i32 / 365
        })
    }
    /// What moves a party's support away from its base, in tenths of a percent.
    pub fn support_reasons(&self, id: &CountryId, party: &PartyId) -> Reasons {
        let p = self.polity(id);
        let c = &self.countries[id];
        let Some(x) = p.party(party) else {
            return vec![];
        };
        let size = x.base + 150;
        let scaled = |v: i32| v * size / 500;
        let mut t: Reasons = vec![];
        let leads = &c.ruling_party == party;
        let partner = !leads && c.coalition.contains(party);
        if p.regime.competitive() && (leads || partner) {
            let share = if leads { 2 } else { 1 };
            let record = ((c.approval - 53) * 3).clamp(-120, 60) * share / 2;
            t.push(("Record in government".into(), scaled(record)));
            let months = (self.day.units() - p.elections.in_power_since.units()) as i32 / 30;
            let wear = ((months - 20).max(0) * 2).min(210) * share / 2;
            t.push(("Time for a change".into(), -scaled(wear)));
            if p.unrest >= 40 {
                t.push(("Disorder".into(), -scaled(p.unrest / 2)));
            }
            let (held, all) = self.regional_balance(id);
            if leads && all > 0 {
                let edge = (held * 100 / all - 50) / 4;
                t.push(("Regional governments".into(), scaled(edge)));
            }
        }
        t.push(("Party chair".into(), scaled((x.appeal - 50) * 6 / 5)));
        t.push(("Unity".into(), scaled((x.cohesion - 55) * 4 / 5)));
        t.push((
            "Local organisation".into(),
            scaled((x.organisation - 50) / 2),
        ));
        let gap = ((x.economy - p.elections.mood_economy).abs()
            + (x.society - p.elections.mood_society).abs())
            / 2;
        t.push(("National mood".into(), scaled(28 - gap)));
        t.push(("Interest groups".into(), scaled(self.party_backing(id, x))));
        t.push((
            "Unequal conditions".into(),
            scaled(self.sway_support(id, party)),
        ));
        t.push((
            "Professions and classes".into(),
            self.people_shift(id, party),
        ));
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub(super) fn parties_monthly(&mut self, content: &Content, id: &CountryId) {
        self.drift_mood(id);
        self.drift_support(id);
        self.drift_organisations(id);
        self.check_pledges(id);
        self.chairs_change(content, id);
        if self.polity(id).regime.competitive() {
            self.parties_rise_and_fall(content, id);
        } else {
            self.underground_monthly(id);
        }
    }
    /// Voters tire of whatever they are given and lean the other way.
    fn drift_mood(&mut self, id: &CountryId) {
        let Some((economy, society)) = self.own_party(id).map(|x| (x.economy, x.society)) else {
            return;
        };
        let years = self.years_in_power(id).min(8);
        let (a, b) = (
            self.roll(&format!("mood:e:{}", id.0), 5) - 2,
            self.roll(&format!("mood:s:{}", id.0), 5) - 2,
        );
        let e = &mut self.polity_mut(id).elections;
        for (now, party, noise) in [
            (&mut e.mood_economy, economy, a),
            (&mut e.mood_society, society, b),
        ] {
            let target = -party * years / 8;
            *now = (*now + (target - *now).signum() + noise / 2).clamp(-60, 60);
        }
    }
    fn drift_support(&mut self, id: &CountryId) {
        let competitive = self.polity(id).regime.competitive();
        let wanted: Vec<i32> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| (x.base + total(&self.support_reasons(id, &x.id))).max(4))
            .collect();
        let bases: i32 = self.polity(id).parties.iter().map(|x| x.base).sum();
        let all = i64::from(wanted.iter().sum::<i32>() + (1000 - bases).max(30));
        let noise: Vec<(i32, i32)> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| {
                (
                    self.roll(&format!("support:{}", x.id.0), 9) - 4,
                    self.roll(&format!("base:{}", x.id.0), 5) - 2,
                )
            })
            .collect();
        // Even loyal voters drift off after eight years of the same faces.
        let ruling = self.countries[id].ruling_party.clone();
        let tired = (self.years_in_power(id) >= 8).then_some(&ruling);
        let p = self.polity_mut(id);
        for ((x, want), (wobble, drift)) in p.parties.iter_mut().zip(wanted).zip(noise) {
            let target = (i64::from(want) * 1000 / all) as i32;
            let small = x.base < 60;
            let gap = target - x.support;
            x.support =
                (x.support + gap / 6 + gap.signum() + if small { wobble / 3 } else { wobble })
                    .clamp(2, 900);
            if competitive {
                // Loyalties follow lasting success or failure, but slowly.
                let pull =
                    (x.support - x.base).clamp(-120, 120) / 40 - i32::from(tired == Some(&x.id));
                x.base = (x.base + pull + if small { drift / 2 } else { drift }).clamp(4, 700);
            }
        }
        for field in [true, false] {
            let sum: i32 = p
                .parties
                .iter()
                .map(|x| if field { x.support } else { x.base })
                .sum();
            if sum > 970 {
                for x in &mut p.parties {
                    let v = if field { &mut x.support } else { &mut x.base };
                    *v = (*v * 970 / sum).max(2);
                }
            }
        }
    }
    fn drift_organisations(&mut self, id: &CountryId) {
        let ruling = self.countries[id].ruling_party.clone();
        let regime = self.polity(id).regime.clone();
        let ids: Vec<PartyId> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| x.id.clone())
            .collect();
        for party in ids {
            let target = total(&self.cohesion_reasons(id, &party)).clamp(5, 95);
            let whim = self.roll(&format!("wing:{}", party.0), 9);
            let in_force: Vec<Statute> = self.polity(id).statutes().collect();
            let legitimacy = self.polity(id).legitimacy;
            let governs = party == ruling;
            self.grant_wishes(id, &party, governs, &in_force);
            let p = self.polity_mut(id);
            let x = p.party_mut(&party).expect("listed party");
            let swing = (x.support - x.base) / 12;
            for f in &mut x.factions {
                let restless = if governs {
                    (legitimacy - 50) / 5
                } else {
                    4 - swing.min(0)
                };
                let quirk = if f.wing as i32 == whim % 3 {
                    whim - 4
                } else {
                    0
                };
                let goal = (52 + restless + swing).clamp(10, 90);
                f.mood =
                    (f.mood + (goal - f.mood) / 6 + (goal - f.mood).signum() + quirk).clamp(0, 100);
            }
            let gap = target - x.cohesion;
            x.cohesion += gap / 5 + gap.signum();
            let gap = 45 + x.base / 30 - x.organisation;
            if whim % 3 == 0 {
                x.organisation = (x.organisation + gap.signum()).clamp(5, 100);
            }
            let dues = 1 + x.organisation / 30 + x.support / 200;
            x.funds = (x.funds + dues).min(if regime.competitive() { 120 } else { 80 });
            x.appeal = (x.appeal + whim / 3 - 1 - (x.appeal - 50) / 12).clamp(10, 90);
        }
    }
    /// A wing that gets its law is pleased for a while and then wants the next one.
    fn grant_wishes(
        &mut self,
        id: &CountryId,
        party: &PartyId,
        governs: bool,
        in_force: &[Statute],
    ) {
        let turn = self.day.units() / 30;
        let regime = self.polity(id).regime.clone();
        let culture = self
            .basic_law(id)
            .map_or_else(|| opening_culture(id, &regime), |b| b.culture);
        for wing in Wing::ALL {
            let p = self.polity(id);
            let x = p.party(party).expect("listed party");
            let old = x.faction(*wing).wants;
            let granted = in_force.contains(&old);
            if !granted && old.suits(&regime).is_ok() {
                continue;
            }
            let taken: Vec<Statute> = x.factions.iter().map(|f| f.wants).collect();
            let wants = wing_wish(p, &culture, &x.speaks_for, *wing, turn, &taken);
            let x = self.polity_mut(id).party_mut(party).expect("listed party");
            let f = &mut x.factions[*wing as usize];
            f.wants = wants;
            if granted && governs {
                f.mood = (f.mood + 24).min(100);
                let text = format!(
                    "The {} celebrate {} and now want {}.",
                    lower(wing_name(&regime, *wing)),
                    lower(old.label()),
                    lower(wants.label())
                );
                self.record_politics(id, false, text);
            }
        }
    }
    /// Promises kept and promises broken, once a party is in office.
    fn check_pledges(&mut self, id: &CountryId) {
        let day = self.day;
        let book: Vec<Statute> = self.polity(id).statutes().collect();
        let ruling = self.countries[id].ruling_party.clone();
        let Some(x) = self.polity_mut(id).party_mut(&ruling) else {
            return;
        };
        let (kept, rest): (Vec<Pledge>, Vec<Pledge>) = x
            .pledges
            .drain(..)
            .partition(|g| g.due.is_some() && book.contains(&g.law));
        let (broken, open): (Vec<Pledge>, Vec<Pledge>) = rest
            .into_iter()
            .partition(|g| g.due.is_some_and(|d| d <= day));
        x.pledges = open;
        x.support = (x.support + 12 * kept.len() as i32 - 18 * broken.len() as i32).clamp(2, 900);
        for g in &kept {
            self.group_remember(id, MemoryTopic::Legitimacy, 5, 540, "A promise kept");
            self.record_politics(id, true, format!("Promise kept: {}.", lower(g.law.label())));
        }
        for g in &broken {
            self.group_remember(id, MemoryTopic::Legitimacy, -7, 720, "A broken promise");
            self.record_politics(
                id,
                true,
                format!(
                    "Voters remember the promise that never came: {}.",
                    lower(g.law.label())
                ),
            );
        }
    }
    pub(super) fn new_chair(
        &mut self,
        id: &CountryId,
        party: &PartyId,
        wing: Option<Wing>,
    ) -> String {
        let day = self.day;
        let name = invented(id, &format!("{}:chair:{}", party.0, day.units()));
        let appeal = 38 + self.roll(&format!("chair:{}", party.0), 32);
        let Some(x) = self.polity_mut(id).party_mut(party) else {
            return name;
        };
        x.chair = name.clone();
        x.chair_since = day;
        x.appeal = appeal;
        if let Some(wing) = wing {
            for f in &mut x.factions {
                f.mood = (f.mood + if f.wing == wing { 20 } else { -8 }).clamp(0, 100);
            }
        }
        name
    }
    fn chairs_change(&mut self, _content: &Content, id: &CountryId) {
        let ruling = self.countries[id].ruling_party.clone();
        let ids: Vec<PartyId> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| x.id.clone())
            .collect();
        for party in ids {
            let x = self.polity(id).party(&party).expect("listed party");
            let served = self.day.units() - x.chair_since.units();
            let weak = x.appeal < 35 || x.support + 80 < x.base;
            let retiring = self.roll(&format!("retire:{}", party.0), 100);
            if party != ruling && served > 500 && retiring < if weak { 12 } else { 1 } {
                self.new_chair(id, &party, None);
            }
        }
        // A divided governing party looks for somebody new at the top.
        let p = self.polity(id);
        let Some(x) = p.party(&ruling) else { return };
        if p.elections.challenge.is_some()
            || p.upheaval.is_some()
            || p.cooldowns.contains_key("challenge")
            || self.day.units() - x.chair_since.units() < 365
        {
            return;
        }
        let danger = self.chair_risk(id);
        if self.roll(&format!("challenge:{}", id.0), 100) < danger {
            let wing = x
                .factions
                .iter()
                .min_by_key(|f| (f.mood, f.wing))
                .map_or(Wing::OldGuard, |f| f.wing);
            let challenger = x.faction(wing).leader.clone();
            let deadline = CampaignDay::new(self.day.units() + CHAIR_CONTEST_DAYS);
            let circle = wing_name(&p.regime, wing);
            let text = format!(
                "{challenger} challenges for the leadership, backed by the {}.",
                lower(circle)
            );
            self.polity_mut(id).elections.challenge = Some(ChairContest {
                wing,
                challenger,
                deadline,
                fighting: false,
            });
            self.record_politics(id, true, text);
        }
    }
    /// Percent chance each month that somebody challenges the chair of the governing party.
    pub fn chair_risk(&self, id: &CountryId) -> i32 {
        let tired = if self.polity(id).regime.competitive() {
            (self.years_in_power(id) - 5).clamp(0, 5) / 2
        } else {
            0
        };
        self.own_party(id).map_or(0, |x| {
            let divided = (48 - x.cohesion).max(0) / 3;
            let falling = (x.base - x.support - 50).max(0) / 15;
            (divided + falling + tired).min(20)
        })
    }
    /// Chance that the chair survives the vote.
    pub fn chair_reasons(&self, id: &CountryId) -> Reasons {
        let Some(x) = self.own_party(id) else {
            return vec![];
        };
        let Some(c) = &self.polity(id).elections.challenge else {
            return vec![];
        };
        let mut t: Reasons = vec![("The chair holds the machine".into(), 52)];
        t.push(("Unity".into(), (x.cohesion - 40) / 2));
        t.push(("Standing with voters".into(), (x.appeal - 50) / 2));
        t.push((
            "Size of the rebel wing".into(),
            -(x.faction(c.wing).weight - 25) / 2,
        ));
        if c.fighting {
            t.push(("A hard fight for every vote".into(), 14));
        }
        t.retain(|(_, v)| *v != 0);
        t
    }
    pub fn chair_odds(&self, id: &CountryId) -> i32 {
        total(&self.chair_reasons(id)).clamp(8, 92)
    }
    pub(super) fn settle_challenge(&mut self, id: &CountryId) {
        let due = self
            .polity(id)
            .elections
            .challenge
            .as_ref()
            .is_some_and(|c| c.deadline <= self.day);
        if !due {
            return;
        }
        let odds = self.chair_odds(id);
        let c = self
            .polity_mut(id)
            .elections
            .challenge
            .take()
            .expect("challenge");
        self.set_politics_cooldown(id, "challenge".into(), 540);
        if self.roll(&format!("contest:{}", id.0), 100) < odds {
            let x = self.own_party_mut(id);
            x.cohesion = (x.cohesion + 12).min(100);
            let f = &mut x.factions[c.wing as usize];
            f.mood = (f.mood - 10).max(0);
            self.record_politics(
                id,
                true,
                "The chair wins the leadership vote. The rebels go quiet.".into(),
            );
        } else {
            self.lose_chair(id, c.wing, &c.challenger);
        }
    }
    pub(super) fn lose_chair(&mut self, id: &CountryId, wing: Wing, winner: &str) {
        let party = self.countries[id].ruling_party.clone();
        self.new_chair(id, &party, Some(wing));
        let elected = self.polity(id).regime.competitive();
        let x = self.own_party_mut(id);
        x.chair = winner.into();
        x.cohesion = (x.cohesion - 4).max(0);
        self.group_remember(id, MemoryTopic::Legitimacy, -5, 365, "Leadership toppled");
        let c = &mut **self.countries.get_mut(id).expect("country");
        if elected {
            c.legislative_support = (c.legislative_support - 4).max(0);
        } else {
            c.elite_support = (c.elite_support - 10).max(0);
        }
        self.record_politics(
            id,
            true,
            format!("{winner} takes the chair after a bitter contest."),
        );
    }

    // ---- Parties are born, split, merge and fade ------------------------------------

    pub(super) fn found_party(
        &mut self,
        id: &CountryId,
        style: usize,
        position: (i32, i32),
        support: i32,
        speaks_for: Vec<GroupKind>,
    ) -> PartyId {
        let day = self.day;
        let serial = self.st_mut().allocate();
        let party = PartyId(format!("{}:new-{serial}", id.0));
        let p = self.polity(id);
        let taken: Vec<&str> = p.parties.iter().map(|x| x.name.as_str()).collect();
        let pool = NEW_NAMES[style];
        let start = (crate::stable_hash(party.0.as_bytes()) >> 17) as usize % pool.len();
        let name = (0..pool.len())
            .map(|i| pool[(start + i) % pool.len()])
            .find(|n| !taken.contains(n))
            .map_or_else(|| format!("{} {}", pool[start], serial), str::to_string);
        // Parties a coup put on ice come back under their own names and with their views.
        let (name, position) = kit_returning_party(&id.0, &taken, position)
            .map_or((name, position), |(name, views)| (name.into(), views));
        let new = Party {
            id: party.clone(),
            name,
            chair: invented(id, &format!("{}:chair", party.0)),
            chair_since: day,
            appeal: 56,
            economy: position.0.clamp(-100, 100),
            society: position.1.clamp(-100, 100),
            support,
            base: support,
            cohesion: 66,
            organisation: 34,
            funds: 25,
            factions: factions(id, &party.0, p, &speaks_for),
            speaks_for,
            pledges: vec![],
            founded: day,
            fading: 0,
            color: None,
            standing: PartyStanding::Open,
        };
        self.polity_mut(id).parties.push(new);
        self.countries
            .get_mut(id)
            .expect("country")
            .seats
            .insert(party.clone(), 0);
        party
    }
    fn parties_rise_and_fall(&mut self, content: &Content, id: &CountryId) {
        self.fade_parties(id);
        self.small_parties_merge(content, id);
        let p = self.polity(id);
        if p.parties.len() >= MAX_PARTIES
            || p.elections.campaign.is_some()
            || p.elections.formation.is_some()
            || p.elections.founding.is_some()
        {
            return;
        }
        // A party at war with itself breaks in two.
        let torn = p
            .parties
            .iter()
            .find(|x| {
                x.cohesion < 30
                    && x.support >= 120
                    && self.day.units() - x.founded.units() > 720
                    && self.roll(&format!("split:{}", x.id.0), 100) < 30 - x.cohesion / 2
            })
            .map(|x| x.id.clone());
        if let Some(party) = torn {
            self.split_party(id, &party);
            return;
        }
        // Outsiders appear when the old parties disappoint.
        let anger = (45 - p.legitimacy).max(0) / 8 + (p.unrest - 25).max(0) / 12;
        let room = p.parties.iter().filter(|x| x.support >= 60).count() < 5;
        if room && self.roll(&format!("newcomer:{}", id.0), 1000) < 5 + 4 * anger {
            let style = if anger >= 3 {
                4
            } else {
                [3, 1, 0, 2][self.roll(&format!("style:{}", id.0), 4) as usize]
            };
            let course = PartyCourse::ALL[style];
            let (position, groups) = (course.position(), course.speaks_for());
            let support = 30 + 5 * anger + self.roll(&format!("launch:{}", id.0), 25);
            for x in &mut self.polity_mut(id).parties {
                let share = x.support * support / 1000;
                x.support = (x.support - share).max(2);
            }
            let party = self.found_party(id, style, position, support, groups);
            let name = self.party_name(content, id, &party);
            self.record_politics(id, true, format!("A new party enters politics: {name}."));
        }
    }
    fn split_party(&mut self, id: &CountryId, party: &PartyId) {
        let x = self.polity(id).party(party).expect("listed party").clone();
        let wing = x
            .factions
            .iter()
            .filter(|f| f.wing != Wing::Centre)
            .min_by_key(|f| (f.mood, f.wing))
            .expect("two outer wings");
        let share = wing.weight * 3 / 4;
        let (style, push) = match wing.wing {
            Wing::Reform => (if x.economy <= 0 { 0 } else { 1 }, (-15, -30)),
            _ => (2, (10, 30)),
        };
        let support = x.support * share / 100;
        let base = x.base * share / 100;
        let new = self.found_party(
            id,
            style,
            (x.economy + push.0, x.society + push.1),
            support,
            x.speaks_for.clone(),
        );
        let leader = wing.leader.clone();
        let weights = [30, 42, 28];
        let p = self.polity_mut(id);
        if let Some(n) = p.party_mut(&new) {
            n.base = base.max(4);
            n.chair = leader.clone();
        }
        let old = p.party_mut(party).expect("listed party");
        old.support = (old.support - support).max(2);
        old.base = (old.base - base).max(4);
        old.cohesion = 52;
        old.organisation = (old.organisation - 8).max(5);
        for f in &mut old.factions {
            f.weight = weights[f.wing as usize];
            f.mood = f.mood.max(48);
        }
        // Members who follow the rebels keep their seats until the next vote.
        for c in &mut p.chambers {
            if c.kind == ChamberKind::Lower {
                let leave = c.seats_of(party) * share / 100;
                chambers::cross_floor(c, party, &new, leave);
            }
        }
        chambers::sort_benches(&mut p.chambers);
        self.share_seats(id);
        let name = self.polity(id).party(&new).expect("new party").name.clone();
        self.record_politics(
            id,
            true,
            format!("{} splits. {leader} walks out and founds {name}.", x.name),
        );
    }
    /// Parties with no voters and no seats close; new ones may merge into a neighbour.
    fn fade_parties(&mut self, id: &CountryId) {
        let coalition = self.countries[id].coalition.clone();
        let ids: Vec<PartyId> = self
            .polity(id)
            .parties
            .iter()
            .map(|x| x.id.clone())
            .collect();
        for party in ids {
            let seats: i32 = self
                .polity(id)
                .chambers
                .iter()
                .map(|c| c.seats_of(&party))
                .sum();
            let x = self.polity_mut(id).party_mut(&party).expect("listed party");
            if x.support >= 25 || seats > 0 && x.support >= 12 {
                x.fading = 0;
                continue;
            }
            x.fading += 1;
            if x.fading < 30 || coalition.contains(&party) {
                continue;
            }
            let (support, name) = (x.support, x.name.clone());
            let heir = {
                let p = self.polity(id);
                let gone = p.party(&party).expect("listed party");
                p.parties
                    .iter()
                    .filter(|o| o.id != party)
                    .max_by_key(|o| (gone.closeness(o), std::cmp::Reverse(&o.id)))
                    .map(|o| (o.id.clone(), o.name.clone()))
            };
            let Some((heir, heir_name)) = heir else {
                continue;
            };
            if let Some(o) = self.polity_mut(id).party_mut(&heir) {
                o.support = (o.support + support).min(900);
            }
            self.drop_party(id, &party, Some(&heir));
            self.record_politics(
                id,
                true,
                format!("{name} dissolves. Most members join {heir_name}."),
            );
        }
    }
    /// A country that starts voting needs somebody to vote for.
    pub(super) fn ensure_rivals(&mut self, id: &CountryId) {
        let live = self
            .polity(id)
            .parties
            .iter()
            .filter(|x| x.base >= 80)
            .count();
        if live >= 2 {
            return;
        }
        for x in &mut self.polity_mut(id).parties {
            x.base = x.base.min(330);
            x.support = x.support.min(330);
        }
        self.found_party(
            id,
            1,
            (15, -35),
            280,
            vec![
                GroupKind::Civic,
                GroupKind::Professionals,
                GroupKind::Business,
            ],
        );
        self.found_party(
            id,
            0,
            (-35, 5),
            200,
            vec![GroupKind::Labour, GroupKind::Farmers],
        );
        for x in &mut self.polity_mut(id).parties {
            x.base = x.base.max(120);
        }
    }
}
