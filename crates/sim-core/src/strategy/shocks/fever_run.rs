//! The course of an epidemic: how it starts, spreads, is found, fought and forgotten.
use super::super::views::target_name;
use super::*;

/// Outbreaks followed at the same time, and records kept of old ones.
const ALIVE: usize = 6;
const KEPT: usize = 14;
/// Outbreaks worth telling a year in the whole world, in hundredths.
const NEW_A_YEAR: i64 = 170;

/// Percent of infections that full epidemic control prevents while patients are few.
pub(super) const TRACED: i64 = 62;

/// What the week needs to know about a country, worked out once.
struct Ward {
    people: i64,
    /// Tracing that works, 0 to 1000.
    tracing: i64,
    /// How exposed people are at their income, in thousandths.
    poor: i64,
    /// Percent of contacts and of arrivals that remain.
    contacts: i64,
    doors: i64,
    provinces: Vec<(String, i64)>,
}
impl World {
    /// Weight of a province as the birthplace of a new disease.
    fn cradle(&self, province: &str) -> i64 {
        let e = exposure_of(province);
        let poor = poverty(income_of(province));
        let people = self.shock_people(province) / 100_000;
        let crowd = people.isqrt() * 4 + people / 8;
        let village = i64::from(1100 - self.urban_share(province));
        crowd * (100 + poor) / 100 * village / 1000 * i64::from(8 + (e.warm - 14).clamp(0, 16)) / 10
    }
    pub(super) fn fevers_monthly(&mut self, content: &Content) {
        let mut dice = self.dice("fever");
        let alive = self
            .st()
            .shocks
            .outbreaks
            .iter()
            .filter(|o| o.over.is_none())
            .count();
        if alive < ALIVE && dice.chance(NEW_A_YEAR * 10_000 / 12) {
            let weights: Vec<(String, i64)> = (self.st().provinces.provinces.keys())
                .map(|id| (id.clone(), self.cradle(id)))
                .collect();
            let all: i64 = weights.iter().map(|w| w.1).sum();
            let mut at = dice.next(all.max(1) as u64) as i64;
            let home = weights.into_iter().find_map(|(id, w)| {
                at -= w;
                (at < 0).then_some(id)
            });
            if let Some(home) = home {
                let way = match dice.next(100) {
                    0..45 => Spreads::Air,
                    45..65 => Spreads::Water,
                    _ => Spreads::Touch,
                };
                self.fever_begins(content, &home, way, &mut dice);
            }
        }
        // Results of the month: weariness, trust and research.
        let ids: Vec<CountryId> = self.st().shocks.nations.keys().cloned().collect();
        for id in ids {
            let p = self.protection_mut(&id);
            if p.curb >= Curb::Restrict {
                p.weary += 1;
            }
            self.curb_bills(&id);
        }
        self.vaccine_month();
        let list = &mut self.st_mut().shocks.outbreaks;
        while list.len() > KEPT {
            let Some(old) = list.iter().position(|o| o.over.is_some()) else {
                break;
            };
            list.remove(old);
        }
    }
    /// Dirty water after a disaster in a poor place.
    pub(super) fn fever_after(&mut self, content: &Content, province: &str) {
        let mut dice = self.dice(&format!("after:{province}"));
        let poor = poverty(income_of(province));
        let alive = self
            .st()
            .shocks
            .outbreaks
            .iter()
            .filter(|o| o.over.is_none())
            .count();
        if alive < ALIVE && (dice.next(1000) as i64) < poor / 3 {
            self.fever_begins(content, province, Spreads::Water, &mut dice);
        }
    }
    pub(super) fn fever_begins(
        &mut self,
        content: &Content,
        home: &str,
        way: Spreads,
        dice: &mut Dice,
    ) {
        let Some(holder) = self.st().province_holder(home).map(str::to_owned) else {
            return;
        };
        // Steep curves again: most diseases neither spread well nor kill often. Those in the
        // air are set so that one kills over a million people in about twenty years and tens
        // of millions about once a century (`epidemics_of_many_campaigns` prints it).
        let rare = |dice: &mut Dice, least: i64, most: i64| {
            (least * 1000 / (dice.next(1000) as i64 + 1)).min(most)
        };
        let (catching, deadly) = match way {
            Spreads::Air => (
                dice.about(100, 60, 105) + rare(dice, 4, 260),
                rare(dice, 800, 12_000),
            ),
            Spreads::Water => (dice.about(100, 110, 180), dice.about(100, 60, 400) * 10),
            Spreads::Touch => (dice.about(100, 60, 135), rare(dice, 6000, 450_000)),
        };
        let place = self.province_name(content, home);
        let name = fever_name(&place, way, dice.next(3));
        let people = self.shock_people(home).max(1);
        let day = self.day;
        let first = Sickness {
            now: (EVERYBODY / people * 40).clamp(1, EVERYBODY / 1000),
            had: 0,
        };
        let id = self.st_mut().allocate();
        self.st_mut().shocks.outbreaks.push(Outbreak {
            id,
            name,
            way,
            catching,
            deadly,
            home: home.into(),
            began: day,
            told: None,
            vaccine: 0,
            over: None,
            sick: [(home.to_string(), first)].into(),
            lands: [(
                holder,
                FeverLand {
                    since: day,
                    ..FeverLand::default()
                },
            )]
            .into(),
        });
    }
    fn wards(&self) -> BTreeMap<String, Ward> {
        let state = self.st();
        let mut out: BTreeMap<String, Ward> = BTreeMap::new();
        for (id, p) in &state.provinces.provinces {
            let people = self.shock_people(id).max(1);
            let w = out.entry(p.holder.clone()).or_insert_with(|| {
                let land = CountryId(p.holder.clone());
                let curb = state
                    .shocks
                    .nations
                    .get(&land)
                    .map_or(Curb::None, |p| p.curb);
                let leak = if curb == Curb::None {
                    0
                } else {
                    self.curb_leak(&land, curb)
                };
                let shut = state.nations.contains_key(&land)
                    && self.polity(&land).law(LawCategory::Migration) == Statute::ClosedBorders;
                Ward {
                    people: 0,
                    tracing: self.protection_of(&p.holder, Safeguard::Clinics).into(),
                    poor: poverty(income_of(&p.holder)),
                    // Smaller states have no rules to choose; people take some care.
                    contacts: if state.nations.contains_key(&land) {
                        curb.contacts() + leak
                    } else {
                        90
                    },
                    doors: curb.doors() / if shut { 2 } else { 1 },
                    provinces: vec![],
                }
            });
            w.people += people;
            w.provinces.push((id.clone(), people));
        }
        out
    }
    pub(super) fn fevers_weekly(&mut self, content: &Content) {
        if self.st().shocks.outbreaks.iter().all(|o| o.over.is_some()) {
            return;
        }
        let wards = self.wards();
        let month = self.shock_month();
        let mut list = std::mem::take(&mut self.st_mut().shocks.outbreaks);
        let mut news: Vec<(u64, String, bool)> = vec![];
        let mut graves: Vec<(String, i64)> = vec![];
        for o in list.iter_mut().filter(|o| o.over.is_none()) {
            let mut dice = self.dice(&format!("week:{}", o.id));
            self.fever_week(o, &wards, month, &mut dice, &mut graves);
            self.fever_travels(o, &wards, &mut dice);
            for code in self.fever_noticed(o, &wards, &mut dice) {
                news.push((o.id, code, true));
            }
            for (code, l) in &o.lands {
                let people = wards.get(code).map_or(1, |w| w.people);
                // A second card once the hospitals are full.
                if l.known && !l.asked && l.week * 100_000 / people.max(1) >= 1 {
                    news.push((o.id, code.clone(), false));
                }
            }
            if o.sick.values().all(|s| s.now == 0) {
                o.over = Some(self.day);
            }
        }
        let ended: Vec<(String, i64, bool)> = (list.iter())
            .filter(|o| o.over == Some(self.day))
            .map(|o| {
                let felt = o.lands.get(&self.player.0).is_some_and(|l| l.known);
                (o.name.clone(), o.dead(), felt)
            })
            .collect();
        self.st_mut().shocks.outbreaks = list;
        for (province, dead) in graves {
            self.harm_people(&province, dead, 0);
        }
        for (id, code, first) in news {
            if first {
                self.fever_found(content, id, &code);
            } else if code == self.player.0 {
                self.fever_land(id, &code, |l| l.asked = true);
                self.shock_calls(content, &format!("fever:{id}:full"));
            }
        }
        for (name, dead, felt) in ended {
            if felt || dead >= 20_000 {
                let text = format!(
                    "the {name} epidemic is over. About {} people died.",
                    super::relief::about(dead)
                );
                let me = self.player.clone();
                let list = if felt { vec![&me] } else { vec![] };
                self.world_news(&list, &text);
            }
        }
    }
    /// One week inside the countries it has reached.
    fn fever_week(
        &self,
        o: &mut Outbreak,
        wards: &BTreeMap<String, Ward>,
        month: i32,
        dice: &mut Dice,
        graves: &mut Vec<(String, i64)>,
    ) {
        let codes: Vec<String> = o.lands.keys().cloned().collect();
        for code in codes {
            let Some(w) = wards.get(&code) else {
                continue;
            };
            let l = o.lands.get_mut(&code).expect("listed");
            let ill: i64 = (w.provinces.iter())
                .filter_map(|(id, people)| {
                    let s = o.sick.get(id)?;
                    Some((i128::from(*people) * i128::from(s.now) / i128::from(EVERYBODY)) as i64)
                })
                .sum();
            // Contact tracing works while there are few patients, and only on what is known.
            let few = 1_000_000 / (1000 + ill / 2);
            let traced = if l.known {
                w.tracing * few / 1000 * TRACED / 100
            } else {
                w.tracing / 12
            };
            // Wells can be cleaned and bodies buried safely however many are ill.
            let traced = match o.way {
                Spreads::Air => traced,
                _ if l.known => traced.max(100 + w.tracing * 45 / 100),
                _ => traced,
            };
            // People keep away from each other when many around them die.
            let fear = (l.week * 1_000_000 / w.people.max(1)
                * if o.way == Spreads::Air { 1 } else { 5 })
            .min(55);
            // Clean water and room to live in stop what spreads through dirt.
            let poor = match o.way {
                Spreads::Air => 850 + w.poor / 4,
                Spreads::Water => 100 + w.poor * 9 / 10,
                Spreads::Touch => 700 + w.poor / 3,
            };
            let rate = o.catching * poor / 1000 * (1000 - traced) / 1000 * w.contacts / 100
                * (100 - fear)
                / 100;
            // Beds run out: the more are ill at once, the more of them die.
            let load = (ill * 1000 / w.people.max(1)).min(20);
            let care = 550 + w.poor + load * 50 - w.tracing / 5;
            l.week = 0;
            // The people of one country meet; roads and towns carry a disease on.
            let mean = i128::from(ill) * i128::from(EVERYBODY) / i128::from(w.people.max(1));
            for (id, people) in &w.provinces {
                let had = o.sick.get(id).copied();
                if had.is_none() && mean == 0 {
                    continue;
                }
                let s = had.unwrap_or_default();
                let guests = (mean as i64) * i64::from(300 + self.urban_share(id)) / 30_000;
                let source = s.now + guests;
                if source == 0 {
                    if let Some(row) = o.sick.get_mut(id) {
                        row.now = 0;
                    }
                    continue;
                }
                let season = if o.way == Spreads::Air {
                    let e = exposure_of(id);
                    88 + i64::from(
                        (month - e.warm_month)
                            .rem_euclid(12)
                            .min((e.warm_month - month).rem_euclid(12)),
                    ) * 4
                } else {
                    100
                };
                let open = (EVERYBODY - s.had).max(0) / 1000 * (1000 - i64::from(l.jabs) * 8 / 10);
                let new = i128::from(source) * i128::from(rate * season / 100) / 100
                    * i128::from(open)
                    / i128::from(EVERYBODY);
                let mut new = dice.about(new as i64, 75, 125).min(open * 6 / 10);
                // Fewer than a handful of patients: the chain may simply break.
                let persons = i128::from(new) * i128::from(*people) / i128::from(EVERYBODY);
                if persons < 12 && dice.next(12) as i128 >= persons {
                    new = 0;
                }
                let died = i128::from(new) * i128::from(*people) / i128::from(EVERYBODY)
                    * i128::from(o.deadly * care / 1000)
                    / 1_000_000;
                let died = died as i64;
                if died > 0 {
                    graves.push((id.clone(), died));
                    l.week += died;
                }
                if new > 0 || s.had > 0 || s.now > 0 {
                    o.sick.insert(
                        id.clone(),
                        Sickness {
                            now: new,
                            had: (s.had + new).min(EVERYBODY),
                        },
                    );
                }
            }
            l.dead += l.week;
            let peak = (ill * 1_000_000 / w.people.max(1)) as i32;
            l.peak = l.peak.max(peak);
        }
    }
    /// Travellers, traders and migrants carry it abroad.
    fn fever_travels(&self, o: &mut Outbreak, wards: &BTreeMap<String, Ward>, dice: &mut Dice) {
        let from: Vec<(String, i64)> = (o.lands.keys())
            .filter_map(|code| {
                let w = wards.get(code)?;
                let ill = (w.provinces.iter())
                    .filter_map(|(id, people)| {
                        Some(
                            (i128::from(*people) * i128::from(o.sick.get(id)?.now)
                                / i128::from(EVERYBODY)) as i64,
                        )
                    })
                    .sum::<i64>();
                (ill >= 20).then(|| (code.clone(), ill))
            })
            .collect();
        for (code, w) in wards {
            if o.lands.contains_key(code) {
                continue;
            }
            // Patients who arrive this week, in thousand-millionths of a person.
            let mut coming: i64 = 0;
            for (source, ill) in &from {
                // Those who are ill in bed or in a village without a road travel little.
                let fit = if o.way == Spreads::Air { 1 } else { 12 };
                coming += ill * self.fever_link(source, code, w) / fit * wards[source].doors / 100;
            }
            let coming = coming * w.doors / 100;
            if coming == 0 || (dice.next(1_000_000_000) as i64) >= coming {
                continue;
            }
            // It arrives where most people travel to.
            let Some((id, people)) = (w.provinces.iter()).max_by_key(|(id, people)| {
                (people * i64::from(100 + self.urban_share(id)), id.clone())
            }) else {
                continue;
            };
            let day = self.day;
            o.sick.insert(
                id.clone(),
                Sickness {
                    now: (EVERYBODY / people.max(&1) * (5 + coming / 1_000_000_000).min(200))
                        .max(1),
                    had: 0,
                },
            );
            o.lands.insert(
                code.clone(),
                FeverLand {
                    since: day,
                    ..FeverLand::default()
                },
            );
        }
    }
    /// Chance that one patient travels from one country to another within the week, in
    /// thousand-millionths: open land borders, travel between rich places, trade.
    fn fever_link(&self, from: &str, to: &str, w: &Ward) -> i64 {
        let size = (w.people / 1_000_000 + 1).isqrt() * 100;
        let rich = |code: &str| 1000 - poverty(income_of(code));
        let mut link = size * (rich(from) + 100) / 1000 * (rich(to) + 100) / 1000 * 40;
        if land_facts(from).is_some_and(|f| f.borders.iter().any(|b| b == to)) {
            link += 250_000;
        }
        let (a, b) = (CountryId(from.into()), CountryId(to.into()));
        if self.is_power(from) && self.is_power(to) && self.st().has_pact(&a, &b, Pact::Trade) {
            link += link / 4;
        }
        if self.free_movement(from, to) {
            link += link / 3;
        }
        link
    }
    /// Countries whose doctors understand this week what they are dealing with.
    fn fever_noticed(
        &self,
        o: &mut Outbreak,
        wards: &BTreeMap<String, Ward>,
        dice: &mut Dice,
    ) -> Vec<String> {
        let warned = o.told.is_some();
        let orgs = &self.st().statecraft.orgs;
        let codes: Vec<String> = o.lands.keys().cloned().collect();
        let mut found = vec![];
        for code in &codes {
            let l = &o.lands[code];
            let Some(w) = wards.get(code).filter(|_| !l.known) else {
                continue;
            };
            let cases: i128 = (w.provinces.iter())
                .filter_map(|(id, people)| {
                    let s = o.sick.get(id)?;
                    Some(i128::from(*people) * i128::from(s.had + s.now) / i128::from(EVERYBODY))
                })
                .sum();
            let many = i64::from(cases.max(1).ilog2());
            let friend = codes
                .iter()
                .any(|c| o.lands[c].known && orgs.both(c, code, OrgArticle::HealthService));
            let odds = w.tracing / 18
                + many * 2
                + if o.deadly >= 10_000 { 12 } else { 0 }
                + if warned { 35 } else { 0 }
                + if friend { 25 } else { 0 }
                - 14;
            if (dice.next(100) as i64) < odds.clamp(1, 95) {
                found.push(code.clone());
            }
        }
        for code in &found {
            o.lands.get_mut(code).expect("listed").known = true;
        }
        found
    }
    /// A common health service obliges its members to report.
    pub(super) fn may_hide_fever(&self, id: &CountryId) -> bool {
        let mut own = self.st().statecraft.orgs.of(&id.0);
        self.may_hush(id) && !own.any(|o| o.in_force() && o.binds(&id.0, OrgArticle::HealthService))
    }
    /// A government learns that the disease is in its country and decides what to say.
    fn fever_found(&mut self, content: &Content, id: u64, code: &str) {
        let Some(o) = self.st().shocks.outbreak(id).cloned() else {
            return;
        };
        let land = CountryId(code.into());
        let first = o.told.is_none();
        let power = self.is_power(code);
        let hide = power
            && first
            && land != self.player
            && self.may_hide_fever(&land)
            && !self.polity(&land).regime.competitive()
            && self.ai_chance(&land, "quiet", 45);
        if power {
            self.protection_mut(&land);
        }
        if hide {
            self.fever_land(id, code, |l| l.hidden = true);
            return;
        }
        if first && land != self.player {
            self.fever_told(content, id, code);
        }
        if land == self.player {
            let text = format!(
                "Doctors have found {} in {}.",
                o.name,
                target_name(content, code)
            );
            self.event(&land, false, text);
            self.shock_calls(content, &format!("fever:{id}:here"));
        }
    }
    fn fever_land(&mut self, id: u64, code: &str, change: impl FnOnce(&mut FeverLand)) {
        let list = &mut self.st_mut().shocks.outbreaks;
        if let Some(l) = (list.iter_mut().find(|o| o.id == id)).and_then(|o| o.lands.get_mut(code))
        {
            change(l);
        }
    }
    /// The world is told.
    pub(super) fn fever_told(&mut self, content: &Content, id: u64, code: &str) {
        let day = self.day;
        let Some(o) = self
            .st_mut()
            .shocks
            .outbreaks
            .iter_mut()
            .find(|o| o.id == id)
        else {
            return;
        };
        if o.told.is_some() {
            return;
        }
        o.told = Some(day);
        // Small local outbreaks stay on the list; the rest of the world reads of the
        // others.
        let loud =
            o.lands.len() > 2 || o.way == Spreads::Air && o.catching >= 130 || o.deadly >= 100_000;
        let text = format!(
            "{} reports an outbreak of {}. {}. {}.",
            target_name(content, code),
            o.name,
            o.catching_word(),
            o.deadly_word()
        );
        if loud && code != self.player.0 {
            self.world_news(&[], &with_articles(&text));
        }
    }
    /// The player answers the first card about a disease.
    pub(super) fn fever_answer(&mut self, content: &Content, id: u64, hide: bool) {
        let me = self.player.clone();
        if hide {
            self.fever_land(id, &me.0, |l| l.hidden = true);
        } else {
            self.fever_told(content, id, &me.0);
        }
    }
    pub(super) fn disclose(&mut self, content: &Content, id: &CountryId, outbreak: u64) {
        self.fever_land(outbreak, &id.0, |l| l.hidden = false);
        self.fever_told(content, outbreak, &id.0);
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            -2,
            540,
            "An epidemic was kept secret",
        );
        self.event(
            id,
            false,
            "The government has told the world about the outbreak.",
        );
    }

    // ---- Research and vaccines ---------------------------------------------------------

    fn vaccine_month(&mut self) {
        let state = self.st();
        let known = |id: &CountryId, key: &str| self.has_tech(id, key);
        // The best laboratories lead; more of them help.
        let mut skill: Vec<i32> = (state.nations.keys())
            .map(|id| {
                16 + [
                    ("modern_pharmacology", 6),
                    ("genome_mapping", 8),
                    ("messenger_vaccines", 30),
                ]
                .iter()
                .filter(|(k, _)| known(id, k))
                .map(|(_, v)| v)
                .sum::<i32>()
            })
            .collect();
        skill.sort_unstable_by(|a, b| b.cmp(a));
        let sharers = state.shocks.nations.values().filter(|p| p.shares).count() as i32;
        let pace = skill.first().copied().unwrap_or(16)
            + skill.iter().skip(1).take(3).sum::<i32>() / 6
            + sharers.min(6) * 2;
        let mut plans: Vec<(u64, Vec<(String, i32)>)> = vec![];
        for o in state
            .shocks
            .outbreaks
            .iter()
            .filter(|o| o.over.is_none() && o.told.is_some())
        {
            let ready = o.vaccine >= 1000;
            let mut rows = vec![];
            if ready {
                for code in o.lands.keys() {
                    let rich = 1000 - poverty(income_of(code));
                    let friend = (state.statecraft.orgs.of(code))
                        .any(|g| g.in_force() && g.binds(code, OrgArticle::HealthService));
                    let step = (rich * 55 / 1000) as i32
                        + if friend { 12 } else { 0 }
                        + 4
                        + sharers.min(5) * 3;
                    rows.push((code.clone(), step));
                }
            }
            plans.push((o.id, rows));
        }
        let mut done = vec![];
        for (id, rows) in plans {
            let Some(o) = self
                .st_mut()
                .shocks
                .outbreaks
                .iter_mut()
                .find(|o| o.id == id)
            else {
                continue;
            };
            // Nobody looks for a cure for a disease that has almost gone.
            let effort = if o.lands.len() >= 5 { pace } else { pace / 3 };
            let before = o.vaccine;
            o.vaccine = (o.vaccine + effort).min(1000);
            if before < 1000 && o.vaccine == 1000 {
                done.push(o.name.clone());
            }
            for (code, step) in rows {
                if let Some(l) = o.lands.get_mut(&code) {
                    l.jabs = (l.jabs + step).min(850);
                }
            }
        }
        for name in done {
            self.world_news(
                &[],
                &format!(
                    "laboratories have a vaccine against {name}. Rich countries receive it first."
                ),
            );
        }
    }

    // ---- Governments run by the computer -------------------------------------------------

    /// The rules a government run by the computer wants this month.
    pub(super) fn curb_wanted(&self, id: &CountryId) -> Curb {
        let state = self.st();
        let worst = (state.shocks.outbreaks.iter())
            .filter(|o| o.over.is_none())
            .filter_map(|o| {
                let l = o.lands.get(&id.0).filter(|l| l.known)?;
                let ill = self.sick_share(o, &id.0) / 1000;
                // Expected deaths a week per hundred million people.
                Some(
                    (ill * o.deadly / 10_000)
                        .max(l.week * 100_000_000 / self.shock_people(&id.0).max(1) / 10),
                )
            })
            .max();
        let Some(worst) = worst else {
            return Curb::None;
        };
        let strict = !self.polity(id).regime.competitive();
        let bar = |v: i64| if strict { v * 2 / 3 } else { v };
        let weary = self.protection(id).weary;
        match worst {
            _ if weary >= 12 => Curb::Advice,
            v if v >= bar(900) && weary < 7 => Curb::Lockdown,
            v if v >= bar(150) => Curb::Restrict,
            _ => Curb::Advice,
        }
    }
    pub(super) fn curbs_ai(&mut self, content: &Content, id: &CountryId) {
        let now = (self.st().shocks.nations.get(id)).map_or(Curb::None, |p| p.curb);
        let want = self.curb_wanted(id);
        if want != now {
            self.ai_order(
                content,
                id,
                StrategyAction::Shock(ShockOrder::SetCurb { curb: want }),
            );
        }
        if want == Curb::None {
            return;
        }
        let rich = income_of(&id.0) >= 15_000;
        if rich && !self.protection(id).shares && self.ai_chance(id, "share", 3) {
            self.ai_order(
                content,
                id,
                StrategyAction::Shock(ShockOrder::ShareVaccines { share: true }),
            );
        }
    }
}
