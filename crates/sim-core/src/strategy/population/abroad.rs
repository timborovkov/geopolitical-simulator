//! Moves between countries: who wants to go where, and who is let through.
//!
//! The wish to go follows living standards, work, safety, distance, language and people
//! already there. How strongly it did so in 2000 is measured once, at the start, against
//! the published balance of every country ([`World::measure_migration`]); from then on
//! only the reasons decide. Laws and border guards act on the wish afterwards.
use super::month::AppealBook;
use super::moves::Move;
use super::*;

/// Largest peoples of a country that are followed on their way abroad.
const EMIGRANT_PEOPLES: usize = 5;
/// Waves the world can follow at once.
pub const MAX_WAVES: usize = 8;

/// A country as somebody looks at it who wonders where to live.
pub(super) struct LandView {
    pub code: String,
    pub people: i64,
    pub living: i32,
    /// Thousandths of the workforce without work.
    pub idle: i32,
    /// People without a proper home for every thousand who have one.
    pub crowd: i32,
    pub at: [i32; 2],
    /// Points lost to war, collapse or rule by fear.
    pub danger: i32,
    pub peoples: BTreeMap<PeopleId, i64>,
    pub main: PeopleId,
    pub borders: &'static [String],
    pub door: Door,
}
/// One wish to move: from where, who, to where, how eager, and how far the door is open.
pub(super) struct Wish {
    from: usize,
    people: PeopleId,
    to: usize,
    weight: i64,
    gate: BorderGate,
}
/// Many people of one kind on the way to one place at the same time.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MigrationWave {
    pub people: PeopleId,
    pub from: String,
    /// The province they make for.
    pub to: String,
    pub until: CampaignDay,
    /// People who have gone so far.
    pub moved: i64,
}
/// Why people of one country want to live in another, in points.
pub type MoveReasons = Vec<(&'static str, i32)>;

/// Doubles every ten points; one at zero points is 1024.
fn eagerness(points: i32) -> i64 {
    const TENTHS: [i64; 10] = [1024, 1097, 1176, 1261, 1351, 1448, 1552, 1663, 1783, 1911];
    let points = points.clamp(-90, 120);
    let (whole, rest) = (points.div_euclid(10), points.rem_euclid(10));
    let v = TENTHS[rest as usize];
    if whole >= 0 { v << whole } else { v >> -whole }
}
fn log2(v: i64) -> i32 {
    63 - v.max(1).leading_zeros() as i32
}
pub(super) fn between(a: &LandView, b: &LandView) -> i64 {
    province_distance(a.at, b.at).isqrt() * 111 / 10
}
/// What people who live outside the country of their people could send there.
pub(super) fn money_home(pop: &PopulationState) -> BTreeMap<String, i64> {
    let mut lands: BTreeMap<PeopleId, BTreeMap<&str, i64>> = BTreeMap::new();
    for p in pop.provinces.values() {
        for c in p
            .communities
            .iter()
            .filter(|c| c.papers == PopPapers::Citizen)
        {
            *lands
                .entry(c.people)
                .or_default()
                .entry(&p.counted_for)
                .or_default() += c.count();
        }
    }
    let homes: BTreeMap<PeopleId, &str> = lands
        .into_iter()
        .filter_map(|(people, at)| {
            at.into_iter()
                .max_by_key(|(code, n)| (*n, std::cmp::Reverse(*code)))
                .map(|(code, _)| (people, code))
        })
        .collect();
    let mut out: BTreeMap<String, i64> = BTreeMap::new();
    for p in pop.provinces.values() {
        for c in p
            .communities
            .iter()
            .filter(|c| c.papers != PopPapers::Citizen)
        {
            if let Some(home) = homes.get(&c.people).filter(|h| **h != p.counted_for) {
                *out.entry((*home).to_string()).or_default() += c.count() * i64::from(c.living);
            }
        }
    }
    out
}
impl World {
    /// Whether citizens of one country may settle in another without asking.
    pub fn free_movement(&self, a: &str, b: &str) -> bool {
        self.strategy
            .as_ref()
            .is_some_and(|s| s.statecraft.orgs.both(a, b, OrgArticle::FreeMovement))
    }
    pub(super) fn land_views(
        &self,
        pop: &PopulationState,
        hard: &BTreeMap<String, i32>,
    ) -> Vec<LandView> {
        struct Sums {
            people: i64,
            living: i64,
            idle: i64,
            labour: i64,
            crowd: i64,
            homes: i64,
            danger: i64,
            at: [i64; 2],
            peoples: BTreeMap<PeopleId, i64>,
        }
        let mut sums: BTreeMap<&str, Sums> = BTreeMap::new();
        for (id, p) in &pop.provinces {
            let s = sums.entry(p.counted_for.as_str()).or_insert(Sums {
                people: 0,
                living: 0,
                idle: 0,
                labour: 0,
                crowd: 0,
                homes: 0,
                danger: 0,
                at: [0; 2],
                peoples: BTreeMap::new(),
            });
            let n = p.count();
            s.people += n;
            s.idle += p.doing(PopJob::Idle);
            s.labour += p.labour();
            s.crowd += (n - p.homes).max(0);
            s.homes += p.homes;
            s.danger += n * i64::from(hard.get(id).copied().unwrap_or(0));
            let at = province_place(id);
            s.at[0] += n * i64::from(at[0]);
            s.at[1] += n * i64::from(at[1]);
            for c in &p.communities {
                s.living += c.count() * i64::from(c.living);
                *s.peoples.entry(c.people).or_default() += c.count();
            }
        }
        let unions: Vec<&Organisation> = self
            .st()
            .statecraft
            .orgs
            .list
            .iter()
            .filter(|o| o.in_force() && o.has(OrgArticle::FreeMovement))
            .take(64)
            .collect();
        sums.into_iter()
            .filter(|(_, s)| s.people > 0)
            .map(|(code, s)| {
                let state = self.st();
                let id = CountryId(code.into());
                let unrest = state.politics.countries.get(&id).map_or_else(
                    || {
                        state
                            .minors
                            .get(code)
                            .map_or(0, |m| (30 - m.stability).max(0) / 2)
                    },
                    |p| (p.unrest - 40).max(0) / 4,
                );
                LandView {
                    code: code.into(),
                    people: s.people,
                    living: (s.living / s.people) as i32,
                    idle: (s.idle * 1000 / s.labour.max(1)) as i32,
                    crowd: (s.crowd * 1000 / s.homes.max(1)) as i32,
                    at: [(s.at[0] / s.people) as i32, (s.at[1] / s.people) as i32],
                    danger: (s.danger / s.people) as i32 * 2
                        + unrest
                        + pop.countries.get(code).map_or(0, |b| b.bound / 12),
                    main: s
                        .peoples
                        .iter()
                        .max_by_key(|(id, n)| (**n, std::cmp::Reverse(**id)))
                        .map(|(id, _)| *id)
                        .expect("inhabited"),
                    peoples: s.peoples,
                    borders: land_facts(code).map_or(&[], |f| &f.borders),
                    door: self.door(pop, code, &unions),
                }
            })
            .collect()
    }
    /// Reasons that are the same for everybody who moves from `a` to `b`.
    fn common_reasons(a: &LandView, b: &LandView, far: i64) -> [(&'static str, i32); 6] {
        let near = if a.borders.contains(&b.code) { 10 } else { 0 };
        [
            ("Standard of living", (b.living - a.living).clamp(-50, 50)),
            ("Work to be found", ((a.idle - b.idle) / 12).clamp(-15, 15)),
            ("Crowded homes there", -(b.crowd / 14).min(20)),
            ("Safety", (a.danger - b.danger).clamp(-60, 60)),
            ("Distance", near - (far / 250).min(45) as i32),
            (
                "Free movement",
                if a.door.unions & b.door.unions != 0 {
                    8
                } else {
                    0
                },
            ),
        ]
    }
    /// People from a neighbour or a large country who live somewhere without being listed in
    /// the opening table. Without them the first arrivals would look like a new wave.
    fn unlisted(a: &LandView, b: &LandView, people: PeopleId) -> i64 {
        let n = a.peoples.get(&people).copied().unwrap_or(0);
        if a.borders.contains(&b.code) {
            (n / 1000).min(b.people / 100)
        } else {
            (n / 10_000).min(b.people / 1000)
        }
    }
    /// Reasons of one people: those who went before them, and the language.
    fn own_reasons(there: i64, b: &LandView, people: PeopleId) -> [(&'static str, i32); 2] {
        [
            (
                "Relatives and neighbours there",
                (log2(there / 20_000 + 1) * 4).min(36),
            ),
            ("Language", (b.main.closeness(people) * 8).min(20)),
        ]
    }
    /// Why a people of country `a` would rather live in country `b`.
    fn reasons_between(a: &LandView, b: &LandView, people: PeopleId) -> MoveReasons {
        let there = b.peoples.get(&people).copied().unwrap_or(0) + Self::unlisted(a, b, people);
        let mut out = Self::common_reasons(a, b, between(a, b)).to_vec();
        out.extend(Self::own_reasons(there, b, people));
        out
    }
    /// The reasons for the largest people of `from`, for the interface.
    pub fn migration_reasons(&self, from: &str, to: &str) -> MoveReasons {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let hard = self.hardships(&state.population);
        let views = self.land_views(&state.population, &hard);
        let find = |code: &str| views.iter().find(|v| v.code == code);
        match (find(from), find(to)) {
            (Some(a), Some(b)) => Self::reasons_between(a, b, a.main),
            _ => vec![],
        }
    }
    /// Everybody who might go: origin, people, destination and eagerness.
    fn wishes_abroad(views: &[LandView]) -> Vec<Wish> {
        // Where every people lives, by country, so that nothing is looked up twice.
        let mut held: BTreeMap<PeopleId, Vec<i64>> = BTreeMap::new();
        for (i, v) in views.iter().enumerate() {
            for (people, n) in &v.peoples {
                held.entry(*people).or_insert_with(|| vec![0; views.len()])[i] = *n;
            }
        }
        // Large countries have more room for newcomers, but not in proportion.
        let room: Vec<i64> = views
            .iter()
            .map(|b| (b.people / 1000).isqrt() + 1)
            .collect();
        let mut out = vec![];
        for (o, a) in views.iter().enumerate() {
            let mut peoples: Vec<(PeopleId, i64)> = a
                .peoples
                .iter()
                .filter(|(_, n)| **n >= 5000)
                .map(|(p, n)| (*p, *n))
                .collect();
            peoples.sort_by_key(|(p, n)| (-*n, *p));
            peoples.truncate(EMIGRANT_PEOPLES);
            let common: Vec<(i32, i64)> = views
                .iter()
                .map(|b| {
                    let far = between(a, b);
                    let points = Self::common_reasons(a, b, far)
                        .iter()
                        .map(|(_, v)| *v)
                        .sum();
                    (points, far)
                })
                .collect();
            for (people, n) in peoples {
                let there = &held[&people];
                for (d, b) in views.iter().enumerate() {
                    if d == o {
                        continue;
                    }
                    let (points, far) = common[d];
                    let kin: i32 =
                        Self::own_reasons(there[d] + Self::unlisted(a, b, people), b, people)
                            .iter()
                            .map(|(_, v)| *v)
                            .sum();
                    let weight = eagerness(points + kin) * (n / 1000 + 1) / 1000 * room[d];
                    if weight == 0 {
                        continue;
                    }
                    let gate = gate(a, b, far);
                    if gate.all() > 0 {
                        out.push(Wish {
                            from: o,
                            people,
                            to: d,
                            weight,
                            gate,
                        });
                    }
                }
            }
        }
        out
    }
    /// Find how readily each country let people go and drew them in when the campaign
    /// began, so that the first year repeats the published balances.
    pub(super) fn measure_migration(&self, pop: &mut PopulationState) {
        let views = self.land_views(pop, &self.hardships(pop));
        let wishes = Self::wishes_abroad(&views);
        // Even a country in balance sees people come and go.
        let turnover =
            |v: &LandView| land_facts(&v.code).map_or(200, |f| i64::from(f.foreign) * 6 + 60);
        let net = |v: &LandView| land_facts(&v.code).map_or(0, |f| f.net.clamp(-1500, 2500));
        let mut out: Vec<i128> = vec![];
        let mut inn: Vec<i128> = vec![];
        // The published balances do not add up over the world. Gains and losses meet halfway;
        // the ordinary coming and going of each country stays as it is.
        let sum = |sign: i64| -> i128 {
            views
                .iter()
                .map(|v| i128::from(v.people) * i128::from((net(v) * sign).max(0)))
                .sum::<i128>()
                .max(1)
        };
        let (gains, losses) = (sum(1), sum(-1));
        let middle = (gains + losses) / 2;
        for v in &views {
            let people = i128::from(v.people);
            // Flows a year in thousandths of a person.
            let usual = people * i128::from(turnover(v) / 4);
            let lost = people * i128::from((-net(v)).max(0)) * middle / losses;
            let gained = people * i128::from(net(v).max(0)) * middle / gains;
            out.push((usual + lost) / 100);
            inn.push((usual + gained) / 100);
        }
        let mut drive = vec![1_i128 << 20; views.len()];
        let mut draw = vec![1_i128 << 20; views.len()];
        for _ in 0..12 {
            let mut sums = vec![0_i128; views.len()];
            for w in &wishes {
                sums[w.from] += (i128::from(w.weight * w.gate.all() / 1000) * draw[w.to]) >> 20;
            }
            for ((v, sum), want) in drive.iter_mut().zip(sums).zip(&out) {
                *v = ((*want << 20) / sum.max(1)).clamp(1, 1 << 50);
            }
            let mut sums = vec![0_i128; views.len()];
            for w in &wishes {
                sums[w.to] += (i128::from(w.weight * w.gate.all() / 1000) * drive[w.from]) >> 20;
            }
            for ((v, sum), want) in draw.iter_mut().zip(sums).zip(&inn) {
                *v = ((*want << 20) / sum.max(1)).clamp(1, 1 << 50);
            }
        }
        for ((v, drive), draw) in views.iter().zip(drive).zip(draw) {
            if let Some(book) = pop.countries.get_mut(&v.code) {
                book.drive = drive as i64;
                book.draw = draw as i64;
                book.danger = v.danger;
            }
        }
    }
    /// Everybody who crosses a border this month.
    pub(super) fn plan_moves_abroad(
        &self,
        pop: &mut PopulationState,
        appeal: &AppealBook,
        hard: &BTreeMap<String, i32>,
        month: u64,
    ) -> Vec<Move> {
        let views = self.land_views(pop, hard);
        let books: Vec<Option<(i64, i64)>> = views
            .iter()
            .map(|v| pop.countries.get(&v.code).map(|b| (b.drive, b.draw)))
            .collect();
        let mut flows: Vec<(usize, PeopleId, usize, PopPapers, i64, i64, u64)> = vec![];
        for w in Self::wishes_abroad(&views) {
            let (o, d, people, gate) = (w.from, w.to, w.people, w.gate);
            let (a, b) = (&views[o], &views[d]);
            let (Some((drive, _)), Some((_, draw))) = (books[o], books[d]) else {
                continue;
            };
            let yearly =
                (((i128::from(w.weight) * i128::from(drive)) >> 20) * i128::from(draw)) >> 20;
            // Nobody empties a country in a season.
            let yearly = yearly.min(i128::from(a.people) * 40) as i64;
            if yearly < 6000 {
                continue;
            }
            // Thin streams travel as a group now and then, on average as many people.
            let party = (a.people / 40_000).clamp(5, 120);
            let wave = pop
                .waves
                .iter()
                .any(|w| w.from == a.code && w.people == people && in_country(pop, &w.to, &b.code));
            for (papers, share) in [
                (PopPapers::Resident, gate.legal),
                (PopPapers::Without, gate.hidden),
                (PopPapers::Refugee, gate.refuge),
            ] {
                let seed = stir(
                    month,
                    crate::stable_hash(a.code.as_bytes())
                        ^ crate::stable_hash(b.code.as_bytes()).rotate_left(17)
                        ^ crate::stable_hash(people.id().as_bytes()).rotate_left(34)
                        ^ papers as u64,
                );
                let count = whole(
                    yearly,
                    (
                        share * MONTH.0 * if wave { 4 } else { 1 },
                        1000 * 1000 * MONTH.1 * party,
                    ),
                    seed,
                ) * party;
                if count > 0 {
                    flows.push((o, people, d, papers, count, gate.picked, seed));
                }
            }
        }
        let mut lands: BTreeMap<&str, Vec<(&String, &ProvincePeople)>> = BTreeMap::new();
        for (id, p) in &pop.provinces {
            lands
                .entry(p.counted_for.as_str())
                .or_default()
                .push((id, p));
        }
        let mut moves = vec![];
        for (o, people, d, papers, count, picked, seed) in flows {
            Self::route(
                &lands, &pop.waves, appeal, &views[o], &views[d], people, papers, count, picked,
                seed, &mut moves,
            );
        }
        moves
    }
    /// Spread one flow over the provinces it leaves and the ones it makes for.
    #[allow(clippy::too_many_arguments)]
    fn route(
        lands: &BTreeMap<&str, Vec<(&String, &ProvincePeople)>>,
        waves: &[MigrationWave],
        appeal: &AppealBook,
        a: &LandView,
        b: &LandView,
        people: PeopleId,
        papers: PopPapers,
        count: i64,
        picked: i64,
        seed: u64,
        moves: &mut Vec<Move>,
    ) {
        let (from, to) = (&lands[a.code.as_str()], &lands[b.code.as_str()]);
        let origins: Vec<(&String, usize, i64)> = from
            .iter()
            .flat_map(|(id, p)| {
                p.communities
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.people == people)
                    .map(move |(k, c)| (*id, k, c.count()))
            })
            .collect();
        let wave = waves.iter().find(|w| {
            w.from == a.code && w.people == people && to.iter().any(|(id, _)| **id == w.to)
        });
        // Newcomers go where their own people are, to towns and to where there is work.
        let places: Vec<(&String, i64)> = to
            .iter()
            .map(|(id, p)| {
                let own: i64 = p
                    .communities
                    .iter()
                    .filter(|c| c.people == people)
                    .map(Community::count)
                    .sum();
                // Strangers know less about a province than those who live in the country.
                let pull = eagerness(appeal.sum(id) / 2);
                let target = if wave.is_some_and(|w| w.to == **id) {
                    8
                } else {
                    1
                };
                (
                    *id,
                    (p.town_people() / 100 + own) * pull / 1024 * target + 1,
                )
            })
            .collect();
        // A small group does not scatter over the whole country. Over the months every place
        // gets the share that its pull earns.
        let parties = (count / 250 + 1).min(5) as u64;
        let sum = places.iter().map(|(_, w)| *w).sum::<i64>().max(1) as u64;
        let mut goals: BTreeMap<&String, i64> = BTreeMap::new();
        for party in 0..parties {
            let mut draw = (stir(seed, 1000 + party) % sum) as i64;
            let goal = places.iter().find(|(_, w)| {
                draw -= w;
                draw < 0
            });
            if let Some((id, _)) = goal {
                *goals.entry(id).or_default() += 1;
            }
        }
        let held: Vec<i64> = origins.iter().map(|(_, _, n)| *n).collect();
        let weights: Vec<i64> = goals.values().copied().collect();
        // Whoever returns to the country of their own people is a citizen there.
        let papers = if b.main == people {
            PopPapers::Citizen
        } else {
            papers
        };
        // A small flow leaves from a few places, drawn by their size, a large one from all.
        let groups = (count / 150 + 1) as usize;
        let leaving = if groups < origins.len() {
            let all = held.iter().sum::<i64>().max(1);
            let mut out = vec![0; held.len()];
            for g in 0..groups as i64 {
                let part = count * (g + 1) / groups as i64 - count * g / groups as i64;
                let mut draw = (stir(seed, g as u64) % all as u64) as i64;
                let at = held
                    .iter()
                    .position(|n| {
                        draw -= n;
                        draw < 0
                    })
                    .unwrap_or(0);
                out[at] += part;
            }
            // Nobody leaves twice, and nobody is taken who is not there.
            out.iter().zip(&held).map(|(n, h)| *n.min(h)).collect()
        } else {
            labour::take_from(count, &held)
        };
        for ((from, k, _), n) in origins.iter().zip(leaving) {
            if n == 0 || weights.is_empty() {
                continue;
            }
            for ((to, _), n) in goals.iter().zip(apportion(n, &weights)) {
                if n > 0 {
                    moves.push(Move {
                        from: (*from).clone(),
                        community: *k,
                        to: (*to).clone(),
                        count: n,
                        papers,
                        picked,
                        settled: false,
                    });
                }
            }
        }
    }
    /// Start and end waves: once in a while, when life at home falls far short of what
    /// people hope for, thousands make for the same place at once.
    pub(super) fn turn_waves(
        &mut self,
        content: &Content,
        pop: &mut PopulationState,
        appeal: &AppealBook,
        hard: &BTreeMap<String, i32>,
        month: u64,
    ) {
        let today = self.day;
        pop.waves.retain(|w| w.until > today);
        if pop.waves.len() >= MAX_WAVES {
            return;
        }
        let views = self.land_views(pop, hard);
        let mut news: Vec<(String, String, PeopleId)> = vec![];
        for a in &views {
            let seed = stir(month, crate::stable_hash(a.code.as_bytes()) ^ 0x77);
            let Some(book) = pop.countries.get(&a.code) else {
                continue;
            };
            // Points of living lost against the start, and danger, make people leave together.
            let despair = (book.first.living - a.living) * 2 + a.danger - book.danger;
            if despair < 12
                || a.people < 500_000
                || pop.waves.iter().any(|w| w.from == a.code)
                || (seed % 1000) as i32 >= (despair * 2).min(120)
            {
                continue;
            }
            let goal = views
                .iter()
                .filter(|b| b.code != a.code)
                .map(|b| {
                    let points: i32 = Self::reasons_between(a, b, a.main)
                        .iter()
                        .map(|(_, v)| *v)
                        .sum();
                    (points, b)
                })
                .filter(|(points, _)| *points > 10)
                .max_by_key(|(points, b)| (*points, std::cmp::Reverse(&b.code)));
            let Some((_, b)) = goal else {
                continue;
            };
            let Some(to) = pop
                .provinces
                .iter()
                .filter(|(_, p)| p.counted_for == b.code)
                .max_by_key(|(id, p)| {
                    (
                        appeal.sum(id) + log2(p.town_people()),
                        std::cmp::Reverse(*id),
                    )
                })
                .map(|(id, _)| id.clone())
            else {
                continue;
            };
            pop.waves.push(MigrationWave {
                people: a.main,
                from: a.code.clone(),
                to: to.clone(),
                until: CampaignDay::new(today.units() + 180 + (seed >> 12) as u32 % 360),
                moved: 0,
            });
            news.push((a.code.clone(), b.code.clone(), a.main));
            if pop.waves.len() >= MAX_WAVES {
                break;
            }
        }
        for (from, to, people) in news {
            let ids = [CountryId(from.clone()), CountryId(to.clone())];
            let involved: Vec<&CountryId> = ids
                .iter()
                .filter(|id| self.countries.contains_key(id))
                .collect();
            let text = format!(
                "Thousands of {} leave {} for {}.",
                people.name(),
                super::super::views::target_name(content, &from),
                super::super::views::target_name(content, &to)
            );
            self.world_news(&involved, &text);
        }
    }
}
fn in_country(pop: &PopulationState, province: &str, code: &str) -> bool {
    pop.provinces
        .get(province)
        .is_some_and(|p| p.counted_for == code)
}
