//! Shared currencies that governments found, join and leave on their own terms.
//!
//! A host invites partners and proposes terms. Every partner answers for its own reasons:
//! trade, how alike the economies are, debts, what it gives up, and what its people think.
//! It agrees, asks for one change, or refuses. The host may propose again, then signs with
//! those who agreed. After the preparation the money starts, if enough of them still want it.
use super::*;

pub const TALKS_DAYS: u32 = 360;
pub const EXIT_PREPARATION_DAYS: u32 = 360;
const ANSWER_DAYS: u32 = 90;
const MOST_FOUNDERS: usize = 12;
/// Two countries of 2000 whose treaty lets them stay out of the euro (Treaty on European
/// Union, 1992: the protocols on Denmark and on the United Kingdom).
const EURO_OPT_OUTS: [&str; 2] = ["DNK", "GBR"];
/// Share of the world's output above which strangers save in a shared currency, in percent.
const TRUSTED_SHARE: i64 = 8;

simple_enum!(
    /// How the common bank weighs its members.
    MoneyVotes { BySize => "By size", Equal => "One each" }
);
simple_enum!(
    /// The rate at which old money is changed into the new.
    MoneyEntry { Market => "Market rate", Low => "5% below it" }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SharedMoneyTerms {
    pub name: String,
    /// Everyone invited, without the host.
    pub partners: Vec<CountryId>,
    /// Where the common bank sits.
    pub seat: CountryId,
    /// Yearly rise of prices the bank aims for.
    pub aim: i32,
    pub votes: MoneyVotes,
    /// Most debt a member may owe, in percent of output; 0 for no rule.
    pub debt_limit: i32,
    pub entry: MoneyEntry,
    /// Code of a shared currency the host asks to join, instead of founding one.
    #[serde(default)]
    pub into: Option<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoneyWish {
    Votes(MoneyVotes),
    SeatWithUs,
    Aim(i32),
    DebtLimit(i32),
    Entry(MoneyEntry),
}
impl MoneyWish {
    pub fn text(self) -> String {
        match self {
            Self::Votes(MoneyVotes::Equal) => "wants one vote for each member".into(),
            Self::Votes(MoneyVotes::BySize) => "wants votes by size".into(),
            Self::SeatWithUs => "wants the bank's seat".into(),
            Self::Aim(v) => format!("wants the bank to aim for {}", rate_text(v)),
            Self::DebtLimit(0) => "wants no rule on debt".into(),
            Self::DebtLimit(v) => format!("wants a debt limit of {v}% of GDP"),
            Self::Entry(MoneyEntry::Low) => "wants to enter below the market rate".into(),
            Self::Entry(MoneyEntry::Market) => "wants to enter at the market rate".into(),
        }
    }
    pub fn apply(self, terms: &mut SharedMoneyTerms, who: &CountryId) {
        match self {
            Self::Votes(v) => terms.votes = v,
            Self::SeatWithUs => terms.seat = who.clone(),
            Self::Aim(v) => terms.aim = v,
            Self::DebtLimit(v) => terms.debt_limit = v,
            Self::Entry(v) => terms.entry = v,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoneyAnswer {
    /// The player has not answered yet.
    Waiting,
    Agreed,
    Wants(MoneyWish),
    Refused,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SharedMoneyTalks {
    pub host: CountryId,
    pub terms: SharedMoneyTerms,
    pub answers: BTreeMap<CountryId, MoneyAnswer>,
    pub since: CampaignDay,
    /// Day the money starts, once signed.
    pub starts: Option<CampaignDay>,
}
impl SharedMoneyTalks {
    pub fn agreed(&self) -> impl Iterator<Item = &CountryId> {
        let yes = self
            .answers
            .iter()
            .filter(|(_, a)| **a == MoneyAnswer::Agreed);
        yes.map(|(c, _)| c)
    }
    pub fn takes_part(&self, id: &CountryId) -> bool {
        self.host == *id || self.agreed().any(|c| c == id)
    }
}
/// The money a member gave up, and what it was worth in the shared one.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MoneyGivenUp {
    pub old_units: i64,
    pub quote: i64,
    pub shared: i64,
}

fn lower_first(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(first) = out.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    out
}
impl World {
    /// Talks this government leads or was invited to.
    pub fn money_talks_of(&self, id: &CountryId) -> impl Iterator<Item = &SharedMoneyTalks> {
        let talks = self.finance_state().map_or(&[][..], |f| &f.money_talks[..]);
        talks
            .iter()
            .filter(move |t| t.host == *id || t.answers.contains_key(id))
    }
    pub(super) fn money_talks_valid(&self) -> bool {
        let talks = &self.fin().money_talks;
        let known = |c: &CountryId| self.fin().nations.contains_key(c);
        talks.iter().enumerate().all(|(i, t)| {
            known(&t.host)
                && talks[..i].iter().all(|o| o.host != t.host)
                && !t.answers.contains_key(&t.host)
                && t.answers.keys().all(known)
                && t.since <= self.day
                && (3..=30).contains(&t.terms.name.len())
                && (0..=600).contains(&t.terms.aim)
                && (0..=150).contains(&t.terms.debt_limit)
                && (t.starts.is_none() || t.answers.values().all(|a| *a == MoneyAnswer::Agreed))
        })
    }
    fn talks_led_by(&self, id: &CountryId) -> Option<usize> {
        self.fin().money_talks.iter().position(|t| t.host == *id)
    }
    /// Is this country already bound by signed talks?
    pub(super) fn money_signed(&self, id: &CountryId) -> bool {
        self.fin()
            .money_talks
            .iter()
            .any(|t| t.starts.is_some() && t.takes_part(id))
    }
    /// Does the world save in this shared currency? Only in a large one that floats.
    pub(super) fn weigh_unions(&mut self, content: &Content) {
        let sizes: BTreeMap<CountryId, i64> = (self.fin().nations.keys())
            .map(|c| (c.clone(), self.gdp(content, c)))
            .collect();
        let world: i64 = sizes.values().sum();
        for u in &mut self.fin_mut().currency_unions {
            let own: i64 = u.members.iter().map(|m| sizes[m]).sum();
            u.trusted = u.code == EURO || own * 100 > world * TRUSTED_SHARE;
        }
    }
    /// A treaty that lets this country keep its own money while others take the euro.
    pub fn euro_opt_out(&self, id: &CountryId) -> bool {
        EURO_OPT_OUTS.contains(&id.0.as_str()) && !self.coin(id).opt_out_ended
    }
    /// Terms put in order, or why they cannot be proposed.
    fn settled_terms(
        &self,
        host: &CountryId,
        terms: &SharedMoneyTerms,
    ) -> Result<SharedMoneyTerms, String> {
        let mut t = terms.clone();
        if let Some(code) = &t.into {
            if code == EURO {
                return Err("The euro has conditions of its own.".into());
            }
            let Some(u) = self.fin().currency_unions.iter().find(|u| u.code == *code) else {
                return Err("Nobody shares that currency.".into());
            };
            if u.members.contains(host) {
                return Err("You use that currency already.".into());
            }
            t.name = u.name.clone();
            t.partners = u.members.clone();
            t.seat = u.members[0].clone();
            t.aim = self.coin(&u.members[0]).target;
            t.votes = u.votes;
            t.debt_limit = u.debt_limit;
            t.entry = MoneyEntry::Market;
            return Ok(t);
        }
        t.name = t.name.trim().to_string();
        let proper = |c: char| c.is_alphabetic() || c == ' ' || c == '-';
        if !(3..=30).contains(&t.name.len()) || !t.name.chars().all(proper) {
            return Err("Give the money a name of 3 to 30 letters.".into());
        }
        if self.fin().currency_unions.iter().any(|u| u.name == t.name) {
            return Err("A shared currency has that name already.".into());
        }
        t.partners.sort();
        t.partners.dedup();
        t.partners.retain(|c| c != host);
        if t.partners.is_empty() {
            return Err("Invite at least one other country.".into());
        }
        if t.partners.len() >= MOST_FOUNDERS {
            return Err(format!("At most {MOST_FOUNDERS} countries can found one."));
        }
        for c in &t.partners {
            if !self.fin().nations.contains_key(c) {
                return Err("Choose governments that still exist.".into());
            }
            if self.st().at_war(host, c) {
                return Err("You are at war with one of them.".into());
            }
        }
        if t.seat != *host && !t.partners.contains(&t.seat) {
            return Err("The bank has to sit in one of the member countries.".into());
        }
        if !(0..=600).contains(&t.aim) {
            return Err("Choose an aim between 0% and 6%.".into());
        }
        if t.debt_limit != 0 && !(40..=150).contains(&t.debt_limit) {
            return Err("A debt limit lies between 40% and 150% of GDP.".into());
        }
        Ok(t)
    }
    /// Income a head, in dollars.
    fn income_a_head(&self, content: &Content, id: &CountryId) -> i64 {
        let c = &self.countries[id];
        self.gdp(content, id).saturating_mul(1_000_000) / (c.population.0 as i64).max(1)
    }
    /// Would this country share a currency with the others on these terms, reason by reason?
    pub fn shared_money_welcome(
        &self,
        content: &Content,
        host: &CountryId,
        terms: &SharedMoneyTerms,
        id: &CountryId,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let p = self.purse(id);
        let size = self.gdp(content, id);
        // A member that is asked to let someone in only judges the newcomer.
        let growing = terms.into.is_some();
        let inside = growing && id != host;
        let others: Vec<&CountryId> = if inside {
            vec![host]
        } else {
            let all = std::iter::once(host).chain(&terms.partners);
            all.filter(|c| *c != id).collect()
        };
        let trade: i64 = others
            .iter()
            .map(|c| self.trade_value(content, id, c))
            .sum();
        a.add(
            "Trade without exchange costs",
            ((trade * 10_000 / size) as i32 / 6).min(16),
        );
        let close = |c: &CountryId| {
            self.sc().orgs.close_pair(&id.0, &c.0)
                || content
                    .strategy
                    .as_ref()
                    .is_some_and(|r| r.adjacent(id, c) || r.neighbourhood(id, c))
        };
        let near = others.iter().filter(|c| close(c)).count();
        a.add("Neighbours and partners", (near * 10 / others.len()) as i32);
        let weight: i64 = others.iter().map(|c| self.gdp(content, c)).sum();
        let mean = |f: &dyn Fn(&CountryId) -> i64| {
            let sum: i128 = others
                .iter()
                .map(|c| i128::from(self.gdp(content, c)) * i128::from(f(c)))
                .sum();
            (sum / i128::from(weight.max(1))) as i64
        };
        let (mine, theirs) = (
            self.income_a_head(content, id).max(1),
            mean(&|c| self.income_a_head(content, c)).max(1),
        );
        let ratio = mine.max(theirs) * 100 / mine.min(theirs);
        a.add(
            "How alike the economies are",
            (12 - (ratio - 100) / 12).clamp(-25, 12) as i32,
        );
        let gap = i64::from(p.inflation) - mean(&|c| i64::from(self.purse(c).inflation));
        a.add(
            "Prices rise at another pace",
            -((gap.abs() - 150).max(0) / 40).min(25) as i32,
        );
        let debts = others.iter().map(|c| self.debt_share(content, c) / 100);
        let deep = debts.max().unwrap_or(0) as i32;
        let open = |c: &CountryId| self.polity(c).regime.competitive();
        let unlike = others.iter().filter(|c| open(c) != open(id)).count();
        a.add(
            "Another system of rule",
            -((unlike * 14 / others.len()) as i32),
        );
        let guard = if terms.debt_limit > 0 { 2 } else { 1 };
        a.add("Debts of others", -((deep - 70).clamp(0, 60) / 4 / guard));
        if !inside {
            a.add("Gives up its own money", -30);
            let world: i64 = (self.fin().nations.keys())
                .map(|c| self.gdp(content, c))
                .sum();
            a.add(
                "A large economy wants its own rate",
                -((size * 300 / world.max(1)) as i32).min(25),
            );
            if TRUSTED_ISSUERS.contains(&id.0.as_str()) {
                a.add("The world saves in its money", -60);
            }
            if self.currency_union_of(id).is_some() {
                a.add("Would have to leave its shared currency", -30);
            }
            let own = (self.debt_share(content, id) / 100) as i32;
            if terms.debt_limit > 0 {
                a.add(
                    "Owes more than the limit",
                    -((own - terms.debt_limit).clamp(0, 60) / 2),
                );
            }
            let crashed = p.money.crises.last();
            let fresh = crashed.is_some_and(|c| self.day.units() < c.day.units() + 1800);
            a.add("Its own money crashed", i32::from(fresh) * 12);
            a.add(
                "Its own prices run away",
                ((p.inflation - 600) / 60).clamp(0, 10),
            );
            // A small country counts for more with one vote each, a large one for less.
            let share = size * 100 / (size + weight).max(1);
            let fair = 100 / (others.len() as i64 + 1);
            let by = ((fair - share) / 5).clamp(-8, 8) as i32;
            a.add(
                "Its say in the bank",
                if terms.votes == MoneyVotes::Equal {
                    by
                } else {
                    -by
                },
            );
            if terms.seat == *id {
                a.add("The bank would sit there", 6);
            }
            let off = (terms.aim - p.money.target).abs();
            a.add("The bank's aim for prices", -(off / 25).min(12));
            let dear = p.currency - self.currency_fair_value(content, id);
            a.add(
                "The rate at entry",
                match terms.entry {
                    MoneyEntry::Market => -(dear / 200).clamp(0, 5),
                    MoneyEntry::Low => (dear / 200).clamp(-5, 5),
                },
            );
            let home = self.home_approval(content, id, CreditMatter::FoundUnion);
            a.add("Views at home", (home.score() / 3).clamp(-14, 10));
        }
        if id != host {
            a.add(
                "Opinion of the host",
                (self.st().opinion(id, host) / 3).clamp(-25, 20),
            );
            if self.rivals_with(id, host) || self.rivals_with(host, id) {
                a.add("Declared rivalry", -40);
            }
        }
        a
    }
    /// The one change that would turn a hesitant partner's answer into a yes.
    pub fn shared_money_wish(
        &self,
        content: &Content,
        host: &CountryId,
        terms: &SharedMoneyTerms,
        id: &CountryId,
    ) -> Option<MoneyWish> {
        if terms.into.is_some() {
            return None;
        }
        let flipped = match terms.votes {
            MoneyVotes::Equal => MoneyVotes::BySize,
            MoneyVotes::BySize => MoneyVotes::Equal,
        };
        let entry = match terms.entry {
            MoneyEntry::Market => MoneyEntry::Low,
            MoneyEntry::Low => MoneyEntry::Market,
        };
        let limit = if terms.debt_limit == 0 { 60 } else { 0 };
        let wishes = [
            MoneyWish::Votes(flipped),
            MoneyWish::Aim(self.coin(id).target),
            MoneyWish::DebtLimit(limit),
            MoneyWish::Entry(entry),
            MoneyWish::SeatWithUs,
        ];
        wishes.into_iter().find(|w| {
            let mut other = terms.clone();
            w.apply(&mut other, id);
            other != *terms
                && self
                    .shared_money_welcome(content, host, &other, id)
                    .accepted()
        })
    }
    fn answer_on(
        &self,
        content: &Content,
        host: &CountryId,
        terms: &SharedMoneyTerms,
        id: &CountryId,
    ) -> MoneyAnswer {
        if *id == self.player {
            return MoneyAnswer::Waiting;
        }
        if self.money_signed(id) || self.coin(id).joining.is_some() {
            return MoneyAnswer::Refused;
        }
        if self
            .shared_money_welcome(content, host, terms, id)
            .accepted()
        {
            return MoneyAnswer::Agreed;
        }
        match self.shared_money_wish(content, host, terms, id) {
            Some(w) => MoneyAnswer::Wants(w),
            None => MoneyAnswer::Refused,
        }
    }
    /// Orders about talks and exits; `None` when the order is about something else.
    pub(super) fn shared_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &MoneyOrder,
    ) -> Option<Result<Quote, String>> {
        let mut q = Quote::default();
        let m = self.coin(id);
        let no = |why: &str| Some(Err(why.to_string()));
        match order {
            MoneyOrder::ProposeUnion { terms } => {
                if self.money_signed(id) {
                    return no("You have already signed for a shared currency.");
                }
                if m.joining.is_some() {
                    return no("The country is preparing for the euro.");
                }
                let rest = self.purse(id).rests.get("talks");
                if let Some(day) = rest.filter(|d| **d > self.day) {
                    return Some(Err(format!("Too soon. Next: {}.", spelled(*day))));
                }
                let terms = match self.settled_terms(id, terms) {
                    Ok(t) => t,
                    Err(why) => return Some(Err(why)),
                };
                // Changed terms cost less than a first proposal.
                q.influence = if self.talks_led_by(id).is_some() {
                    8
                } else {
                    25
                };
                let count = terms.partners.len();
                q.lines.push(if terms.into.is_some() {
                    format!("All {count} members have to agree")
                } else {
                    format!("{count} governments are asked, and each decides for itself")
                });
                if self.currency_union_of(id).is_some() {
                    q.lines
                        .push("You leave your present shared currency on the day it starts".into());
                }
            }
            MoneyOrder::SignUnion => {
                let Some(at) = self.talks_led_by(id) else {
                    return no("There are no talks to sign.");
                };
                let t = &self.fin().money_talks[at];
                if t.starts.is_some() {
                    return no("It is signed.");
                }
                let yes = t.agreed().count();
                if yes == 0 || t.terms.into.is_some() && yes < t.answers.len() {
                    return no("Too few have agreed.");
                }
                if let Err(why) = self.matter_open(id, CreditMatter::FoundUnion) {
                    return Some(Err(why));
                }
                let limit = i64::from(t.terms.debt_limit);
                let share = self.debt_share(content, id) / 100;
                if limit > 0 && share > limit {
                    return Some(Err(format!(
                        "Your debt is {share}% of GDP; your own limit is {limit}%."
                    )));
                }
                q.influence = 30;
                q.days = Some(UNION_PREPARATION_DAYS);
                q.lines
                    .push(format!("{}.", self.credit_route(content, id).0));
                q.lines
                    .push("Until it starts, any of them can still drop out".into());
                q.lines
                    .push("No own rate, no devaluation, no printing afterwards".into());
                q.acceptance = Some(self.home_approval(content, id, CreditMatter::FoundUnion));
            }
            MoneyOrder::AnswerUnion { host, .. } => {
                let open = self.fin().money_talks.iter().find(|t| t.host == *host);
                let Some(t) = open.filter(|t| t.answers.contains_key(id)) else {
                    return no("They have not asked you.");
                };
                if t.starts.is_some() && !t.takes_part(id) {
                    return no("They have signed without you.");
                }
                if t.answers[id] == MoneyAnswer::Agreed && t.starts.is_some() {
                    q.lines
                        .push("Dropping out now is taken badly (−15 opinion)".into());
                }
                q.influence = 5;
            }
            MoneyOrder::LeaveTalks => {
                let Some(at) = self.talks_led_by(id) else {
                    return no("You lead no talks.");
                };
                if self.fin().money_talks[at].starts.is_some() {
                    q.lines
                        .push("Everyone who signed takes it badly (−15 opinion)".into());
                }
                q.influence = 5;
            }
            MoneyOrder::PrepareExit => {
                if m.regime != CurrencyRegime::Union {
                    return no("You have your own currency.");
                }
                if m.leaving.is_some() {
                    return no("The way out is being prepared.");
                }
                if let Err(why) = self.matter_open(id, CreditMatter::LeaveUnion) {
                    return Some(Err(why));
                }
                q.influence = 45;
                q.days = Some(EXIT_PREPARATION_DAYS);
                q.lines
                    .push("Notes are printed and debts sorted out before the change".into());
                q.lines
                    .push("Half of the debt held abroad is changed into the new money".into());
                q.lines
                    .push("Savers see it coming, and money leaves month by month".into());
                q.lines
                    .push("Other members take it better than a sudden exit (−8 opinion)".into());
                q.acceptance = Some(self.home_approval(content, id, CreditMatter::LeaveUnion));
            }
            MoneyOrder::StayInUnion => {
                if m.leaving.is_none() {
                    return no("No exit is being prepared.");
                }
                q.influence = 10;
                q.lines
                    .push("Money that has left comes back only slowly".into());
            }
            MoneyOrder::EndOptOut => {
                if !self.euro_opt_out(id) {
                    return no("You have no opt-out from the euro.");
                }
                if let Err(why) = self.matter_open(id, CreditMatter::JoinUnion) {
                    return Some(Err(why));
                }
                q.influence = 30;
                q.lines
                    .push("The way to the euro is open afterwards. It is not entry itself".into());
                let mut a = self.home_approval(content, id, CreditMatter::JoinUnion);
                a.add("People are used to their own money", -8);
                q.acceptance = Some(a);
            }
            _ => return None,
        }
        Some(Ok(q))
    }
    pub(super) fn shared_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &MoneyOrder,
        refused: bool,
    ) -> Result<bool, String> {
        let day = self.day;
        let later = |days: u32| CampaignDay::new(day.units() + days);
        let me = name(content, id);
        let matter = match order {
            MoneyOrder::SignUnion => Some(CreditMatter::FoundUnion),
            MoneyOrder::PrepareExit => Some(CreditMatter::LeaveUnion),
            MoneyOrder::EndOptOut => Some(CreditMatter::JoinUnion),
            _ => None,
        };
        if let Some(m) = matter
            && !self.settle_matter(content, id, m, refused)
        {
            return Ok(true);
        }
        match order {
            MoneyOrder::ProposeUnion { terms } => {
                let terms = self.settled_terms(id, terms)?;
                let answers: BTreeMap<_, _> = terms
                    .partners
                    .iter()
                    .map(|c| (c.clone(), self.answer_on(content, id, &terms, c)))
                    .collect();
                if answers.contains_key(&self.player) {
                    let player = self.player.clone();
                    let text = if terms.into.is_some() {
                        format!(
                            "{me} asks to join the {}. Your answer is awaited.",
                            terms.name
                        )
                    } else {
                        format!(
                            "{me} invites you to found the {}. Your answer is awaited.",
                            terms.name
                        )
                    };
                    self.event(&player, true, text);
                }
                let yes = answers.values().filter(|a| **a == MoneyAnswer::Agreed);
                let text = format!(
                    "{} of {} governments agree to share the {}.",
                    yes.count(),
                    answers.len(),
                    terms.name
                );
                self.event(id, false, text);
                let talks = SharedMoneyTalks {
                    host: id.clone(),
                    terms,
                    answers,
                    since: day,
                    starts: None,
                };
                match self.talks_led_by(id) {
                    Some(at) => self.fin_mut().money_talks[at] = talks,
                    None => self.fin_mut().money_talks.push(talks),
                }
                self.rest(id, "talks", 30);
            }
            MoneyOrder::SignUnion => {
                let at = self.talks_led_by(id).ok_or("There are no talks to sign.")?;
                let t = &mut self.fin_mut().money_talks[at];
                t.starts = Some(later(UNION_PREPARATION_DAYS));
                t.answers.retain(|_, a| *a == MoneyAnswer::Agreed);
                let t = t.clone();
                let title = &t.terms.name;
                let own = self.shared_money_welcome(content, id, &t.terms, id);
                let why = Self::main_reason(&own.reasons, true);
                let text = if t.terms.into.is_some() {
                    format!("{me} signs to join the {title}.{why}")
                } else {
                    let others: Vec<_> = t.agreed().map(|c| name(content, c)).collect();
                    format!(
                        "{me} signs for a shared {title} with {}.{why}",
                        others.join(", ")
                    )
                };
                self.world_news(&[id], &text);
            }
            MoneyOrder::AnswerUnion { host, yes } => {
                let all = &mut self.fin_mut().money_talks;
                let t = all
                    .iter_mut()
                    .find(|t| t.host == *host)
                    .ok_or("They have not asked you.")?;
                let signed = t.starts.is_some();
                let answer = if *yes {
                    MoneyAnswer::Agreed
                } else {
                    MoneyAnswer::Refused
                };
                t.answers.insert(id.clone(), answer);
                let title = t.terms.name.clone();
                if signed && !yes {
                    self.dropped_out(content, host.clone(), id);
                } else {
                    let says = if *yes { "agrees to" } else { "refuses" };
                    let text = format!("{me} {says} the plan for the {title}.");
                    self.event(id, false, text.clone());
                    if *host != *id {
                        self.event(host, false, text);
                    }
                }
            }
            MoneyOrder::LeaveTalks => {
                let at = self.talks_led_by(id).ok_or("You lead no talks.")?;
                let t = self.fin_mut().money_talks.remove(at);
                if t.starts.is_some() {
                    for c in t.agreed() {
                        self.st_mut().shift_opinion(c, id, -15);
                    }
                    self.world_news(
                        &[id],
                        &format!("{me} gives up the plan for the {}.", t.terms.name),
                    );
                } else {
                    let text = format!("The talks on the {} are over.", t.terms.name);
                    self.event(id, false, text);
                }
                self.rest(id, "talks", 360);
            }
            MoneyOrder::PrepareExit => {
                self.coin_mut(id).leaving = Some(later(EXIT_PREPARATION_DAYS));
                let title = self
                    .currency_union_of(id)
                    .map_or(String::new(), |u| u.name.clone());
                let why = self.leaving_reason(content, id);
                self.world_news(&[id], &format!("{me} prepares to leave the {title}.{why}"));
            }
            MoneyOrder::StayInUnion => {
                self.coin_mut(id).leaving = None;
                self.world_news(&[id], &format!("{me} stays in the shared currency."));
            }
            MoneyOrder::EndOptOut => {
                self.coin_mut(id).opt_out_ended = true;
                self.world_news(&[id], &format!("{me} gives up its opt-out from the euro."));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// Why another government walks out; the player knows its own reasons.
    pub(super) fn leaving_reason(&self, content: &Content, id: &CountryId) -> String {
        if *id == self.player {
            return String::new();
        }
        Self::main_reason(&self.shared_money_strain_parts(content, id), true)
    }
    /// Someone who had signed thinks better of it.
    fn dropped_out(&mut self, content: &Content, host: CountryId, id: &CountryId) {
        self.st_mut().shift_opinion(&host, id, -15);
        let me = name(content, id);
        let Some(at) = self.talks_led_by(&host) else {
            return;
        };
        let terms = self.fin().money_talks[at].terms.clone();
        let title = &terms.name;
        let why = if *id == self.player {
            String::new()
        } else {
            let a = self.shared_money_welcome(content, &host, &terms, id);
            Self::main_reason(&a.reasons, false)
        };
        self.fin_mut().money_talks[at].answers.remove(id);
        self.world_news(
            &[id, &host],
            &format!("{me} drops out of the plan for the {title}.{why}"),
        );
    }
    /// Once a month: answers run out, partners think again, signed money starts.
    pub(super) fn step_money_talks(&mut self, content: &Content) {
        let day = self.day;
        for host in self
            .fin()
            .money_talks
            .iter()
            .map(|t| t.host.clone())
            .collect::<Vec<_>>()
        {
            let Some(at) = self.talks_led_by(&host) else {
                continue;
            };
            let age = day.units() - self.fin().money_talks[at].since.units();
            let t = &mut self.fin_mut().money_talks[at];
            if age > ANSWER_DAYS {
                for a in t.answers.values_mut() {
                    if *a == MoneyAnswer::Waiting {
                        *a = MoneyAnswer::Refused;
                    }
                }
            }
            let Some(starts) = t.starts else {
                if age > TALKS_DAYS {
                    self.fin_mut().money_talks.remove(at);
                    self.event(&host, false, "The talks on a shared currency run out.");
                }
                continue;
            };
            let t = t.clone();
            for c in t.agreed() {
                if *c == self.player {
                    continue;
                }
                let score = self
                    .shared_money_welcome(content, &host, &t.terms, c)
                    .score();
                if score < -10 && self.ai_chance(c, "drop-out", (-score).min(40)) {
                    self.dropped_out(content, host.clone(), c);
                }
            }
            let t = self.fin().money_talks[at].clone();
            let missing = t.terms.into.is_some() && t.answers.len() < t.terms.partners.len();
            if t.answers.is_empty() || missing {
                self.fin_mut().money_talks.remove(at);
                let title = &t.terms.name;
                self.world_news(
                    &[&host],
                    &format!("the plan for the {title} falls through."),
                );
            } else if starts <= day {
                self.fin_mut().money_talks.remove(at);
                self.start_shared_money(content, &t);
            }
        }
    }
    /// Three letters that no other money uses.
    fn fresh_money_code(&self, title: &str) -> String {
        let letters: Vec<char> = title
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_uppercase())
            .collect();
        let free = |c: &str| {
            world_currency(c).is_none()
                && !self.fin().currency_unions.iter().any(|u| u.code == c)
                && !self.fin().nations.keys().any(|n| n.0 == c)
        };
        let first = letters.first().copied().unwrap_or('X');
        let own = letters.iter().skip(1).copied();
        for b in own.clone() {
            for c in own.clone().chain('A'..='Z') {
                let code: String = [first, b, c].iter().collect();
                if free(&code) {
                    return code;
                }
            }
        }
        ('A'..='Z')
            .flat_map(|b| ('A'..='Z').map(move |c| format!("X{b}{c}")))
            .find(|c| free(c))
            .unwrap_or_else(|| "XXX".into())
    }
    fn start_shared_money(&mut self, content: &Content, t: &SharedMoneyTalks) {
        let limit = i64::from(t.terms.debt_limit);
        let founders: Vec<CountryId> = std::iter::once(&t.host)
            .chain(t.agreed())
            .cloned()
            .collect();
        let newcomers: Vec<CountryId> = if t.terms.into.is_some() {
            vec![t.host.clone()]
        } else {
            founders.clone()
        };
        let mut ready = vec![];
        for c in &newcomers {
            let share = self.debt_share(content, c) / 100;
            if limit > 0 && share > limit {
                let text = format!("Debt of {share}% of GDP keeps you out: the limit is {limit}%.");
                self.event(c, true, text);
            } else {
                ready.push(c.clone());
            }
        }
        if let Some(code) = &t.terms.into {
            if ready.is_empty() || !self.fin().currency_unions.iter().any(|u| u.code == *code) {
                return;
            }
            self.change_out(&t.host);
            self.adopt_shared_currency(content, &t.host, code);
            return;
        }
        if ready.len() < 2 {
            let title = &t.terms.name;
            self.world_news(
                &[&t.host],
                &format!("the plan for the {title} falls through."),
            );
            return;
        }
        for c in &ready {
            self.change_out(c);
            if t.terms.entry == MoneyEntry::Low {
                self.jump_currency(c, -500);
            }
        }
        // One unit starts as a dollar of January 2000 in the members' own money, by size.
        let (mut weight, mut quote, mut rate) = (0i128, 0i128, 0i128);
        for c in &ready {
            let w = i128::from((self.gdp(content, c) / 1000).max(1));
            weight += w;
            quote += w * i128::from(self.quote_share(c).max(1));
            rate += w * i128::from(self.purse(c).bank.rate);
        }
        let quote = quote * i128::from(QUOTE_OPENING) / 10_000 / weight;
        let quote = (quote as i64).clamp(1, MOST_QUOTE);
        let rate = (rate / weight) as i32;
        let code = self.fresh_money_code(&t.terms.name);
        let seat = if ready.contains(&t.terms.seat) {
            &t.terms.seat
        } else {
            &ready[0]
        };
        let bank = format!("Common Bank in {}", name(content, seat));
        let history = self.rescaled_history(&ready[0], quote, SAME_UNIT);
        for c in &ready {
            self.give_up_money(c, quote, history.clone(), rate, t.terms.aim);
        }
        ready.sort();
        let title = t.terms.name.clone();
        self.fin_mut().currency_unions.push(CurrencyUnion {
            name: title.clone(),
            members: ready.clone(),
            code,
            bank,
            tie: None,
            votes: t.terms.votes,
            debt_limit: t.terms.debt_limit,
            trusted: false,
        });
        for (i, a) in ready.iter().enumerate() {
            for b in &ready[i + 1..] {
                self.st_mut().shift_opinion(a, b, 8);
                self.st_mut().shift_opinion(b, a, 8);
            }
        }
        let involved: Vec<&CountryId> = ready.iter().collect();
        let names: Vec<_> = ready.iter().map(|c| name(content, c)).collect();
        self.world_news(
            &involved,
            &format!("{} start using the {title}.", names.join(", ")),
        );
    }
    /// The course so far, counted in another unit, so that a chart has no step in it.
    pub(super) fn rescaled_history(&self, id: &CountryId, quote: i64, unit: i64) -> Vec<i32> {
        let last = i128::from(self.quote_share(id).max(1));
        let now = i128::from(quote) * i128::from(SAME_UNIT)
            / i128::from(unit.max(1))
            / i128::from(QUOTE_OPENING / 10_000);
        self.coin(id)
            .quote_history
            .iter()
            .map(|h| (i128::from(*h) * now / last).clamp(0, 100_000_000) as i32)
            .collect()
    }
    /// Own money ends here: from now on the shared one and its bank count.
    pub(super) fn give_up_money(
        &mut self,
        id: &CountryId,
        quote: i64,
        history: Vec<i32>,
        rate: i32,
        aim: i32,
    ) {
        let p = self.purse_mut(id);
        p.bank.mandate = BankMandate::Independent;
        p.bank.rate = rate;
        p.bank.pressed_until = None;
        let m = &mut p.money;
        m.entry = Some(MoneyGivenUp {
            old_units: m.old_units,
            quote: m.quote,
            shared: quote,
        });
        (m.regime, m.tie) = (CurrencyRegime::Union, None);
        m.quote = quote;
        m.quote_history = history;
        m.controls = false;
        m.swap = None;
        m.defended_until = None;
        m.joining = None;
        m.leaving = None;
        m.target = aim;
        m.pressure = 0;
    }
    /// Leave a shared currency without a fight, because another one starts today.
    fn change_out(&mut self, id: &CountryId) {
        if self.currency_union_of(id).is_none() {
            return;
        }
        for m in self.leave_membership(id, 0) {
            self.st_mut().shift_opinion(&m, id, -8);
        }
    }
    /// Off the member list and back to money of one's own at its last worth. `changed` percent
    /// of the debt held abroad moves into the new money, the rest stays in the old.
    pub(super) fn leave_membership(&mut self, id: &CountryId, changed: usize) -> Vec<CountryId> {
        let unions = &mut self.fin_mut().currency_unions;
        let Some(at) = unions.iter().position(|u| u.members.contains(id)) else {
            return vec![];
        };
        let code = unions[at].code.clone();
        unions[at].members.retain(|m| m != id);
        let left = unions[at].members.clone();
        // One country cannot share a currency with itself.
        if left.len() < 2 {
            unions.remove(at);
            for m in &left {
                self.own_money_again(m, &code);
            }
        }
        self.own_money_again(id, &code);
        if let Some(f) = &mut self.countries.get_mut(id).expect("country").financing {
            let mut seen = 0;
            for b in &mut f.instruments {
                if let DebtOrigin::Bond {
                    holder,
                    foreign_money,
                    ..
                } = &mut b.origin
                    && *holder != CreditHolder::Domestic
                    && !*foreign_money
                {
                    seen += changed;
                    if seen >= 100 {
                        seen -= 100;
                    } else {
                        *foreign_money = true;
                    }
                }
            }
        }
        left
    }
    fn own_money_again(&mut self, id: &CountryId, shared: &str) {
        let now = self.coin(id).quote;
        let (unit, quote) = match self.coin_mut(id).entry.take() {
            Some(e) => (
                e.old_units,
                i128::from(now) * i128::from(e.quote) / i128::from(e.shared.max(1)),
            ),
            None => {
                // Founders go back to the money they gave up, at the rate they gave it up at.
                // Others start with one new unit for one of the old.
                let units =
                    |code: &str| world_currency(code).map(|c| i128::from(c.per_dollar_millionths));
                let own = currency_use(&id.0).filter(|u| u.old.is_none() && u.currency != shared);
                let worth = own
                    .and_then(|u| units(&u.currency))
                    .zip(units(shared))
                    .map_or(i128::from(SAME_UNIT), |(own, shared)| {
                        (own * i128::from(SAME_UNIT) / shared).max(1)
                    });
                (
                    worth as i64,
                    i128::from(now) * worth / i128::from(SAME_UNIT),
                )
            }
        };
        let quote = (quote as i64).clamp(1, MOST_QUOTE);
        // Counted while the shared unit still stands, or the last point would be off.
        let last = i128::from(now) / i128::from(QUOTE_OPENING / 10_000);
        let next = i128::from(quote) * i128::from(SAME_UNIT)
            / i128::from(unit)
            / i128::from(QUOTE_OPENING / 10_000);
        let p = self.purse_mut(id);
        p.currency_mark = p.currency;
        let m = &mut p.money;
        for h in &mut m.quote_history {
            *h = (i128::from(*h) * next / last.max(1)).clamp(0, 100_000_000) as i32;
        }
        m.old_units = unit;
        m.quote = quote;
        m.leaving = None;
        (m.regime, m.tie) = (CurrencyRegime::Float, None);
    }
    /// Savers do not wait for the last day of a prepared exit.
    pub(super) fn step_exit(&mut self, content: &Content, id: &CountryId) {
        let Some(due) = self.coin(id).leaving else {
            return;
        };
        if self.currency_union_of(id).is_none() {
            self.coin_mut(id).leaving = None;
        } else if due <= self.day {
            self.leave_currency_union(content, id, true);
        } else {
            let m = self.coin_mut(id);
            m.reserves -= m.reserves / 20;
        }
    }
    /// Once a year members look at each other's books.
    pub(super) fn check_debt_rules(&mut self, content: &Content) {
        for u in self.fin().currency_unions.clone() {
            if u.debt_limit == 0 {
                continue;
            }
            for id in &u.members {
                let share = self.debt_share(content, id) / 100;
                if share <= i64::from(u.debt_limit) {
                    continue;
                }
                for other in u.members.iter().filter(|o| *o != id) {
                    self.st_mut().shift_opinion(other, id, -4);
                }
                let text = format!(
                    "Debt of {share}% of GDP breaks the rule of the {}. Members object.",
                    u.name
                );
                self.event(id, true, text);
            }
        }
    }
    /// How badly one rate for all suits this member, 0 to 100.
    pub fn shared_money_strain(&self, content: &Content, id: &CountryId) -> i32 {
        let parts = self.shared_money_strain_parts(content, id);
        parts.iter().map(|p| p.1).sum::<i32>().clamp(0, 100)
    }
    pub fn shared_money_strain_parts(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Vec<(String, i32)> {
        let Some(u) = self.currency_union_of(id) else {
            return vec![];
        };
        let (mut weight, mut prices) = (0i64, 0i64);
        for m in &u.members {
            let w = (self.gdp(content, m) / 1000).max(1);
            weight += w;
            prices += w * i64::from(self.purse(m).inflation);
        }
        let p = self.purse(id);
        let apart = (i64::from(p.inflation) - prices / weight.max(1)).unsigned_abs() as i32;
        let dear = (p.currency - self.currency_fair_value(content, id)).max(0);
        let mut out = vec![
            ("Prices rise at another pace", (apart - 100).max(0) / 10),
            ("The money is too dear for this economy", dear / 60),
            ("Unrest", (self.polity(id).unrest - 40).max(0)),
            ("Weak credit", (SAFE_GRADE - p.rating).max(0) * 3),
        ];
        out.retain(|p| p.1 > 0);
        out.sort_by_key(|p| -p.1);
        out.into_iter().map(|(l, v)| (l.to_string(), v)).collect()
    }
    /// The weightiest reason, as a sentence for the news; giving up one's own money is no news.
    fn main_reason(reasons: &[(String, i32)], good: bool) -> String {
        let sign = if good { 1 } else { -1 };
        let telling = reasons
            .iter()
            .filter(|(l, v)| v * sign > 0 && l != "Gives up its own money");
        match telling.max_by_key(|(_, v)| v * sign) {
            Some((label, _)) => format!(" Main reason: {}.", lower_first(label)),
            None => String::new(),
        }
    }
    /// Other governments weigh the same things. Nothing here knows what happened after 2000.
    pub(super) fn ai_shared_money(&mut self, content: &Content, id: &CountryId) {
        if let Some(at) = self.talks_led_by(id) {
            let t = self.fin().money_talks[at].clone();
            let waiting = t.answers.values().any(|a| *a == MoneyAnswer::Waiting);
            if t.starts.is_some() || waiting {
                return;
            }
            let wish = t.answers.iter().find_map(|(c, a)| match a {
                MoneyAnswer::Wants(w) => Some((c, *w)),
                _ => None,
            });
            // One round of give and take, unless the change costs the host its own yes.
            if let Some((who, wish)) = wish
                && self.day.units() < t.since.units() + 60
            {
                let mut terms = t.terms.clone();
                wish.apply(&mut terms, who);
                let fine = self
                    .shared_money_welcome(content, id, &terms, id)
                    .accepted();
                if fine && self.money_order(content, id, MoneyOrder::ProposeUnion { terms }) {
                    return;
                }
            }
            if !self.money_order(content, id, MoneyOrder::SignUnion)
                && self.day.units() > t.since.units() + 120
            {
                self.money_order(content, id, MoneyOrder::LeaveTalks);
            }
            return;
        }
        if self.roll(&format!("shared-money:{}", id.0), 1600) >= 1
            || self.currency_trusted(id)
            || self.money_signed(id)
            || self.coin(id).joining.is_some()
        {
            return;
        }
        if let Some(terms) = self.likely_shared_money(content, id) {
            self.money_order(content, id, MoneyOrder::ProposeUnion { terms });
        }
    }
    /// The shared money this country would propose to those near it, if anyone would come.
    pub fn likely_shared_money(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> Option<SharedMoneyTerms> {
        const NAMES: [&str; 8] = [
            "Florin", "Ducat", "Crown", "Taler", "Accord", "Talent", "Solid", "Unity",
        ];
        let rules = content.strategy.as_ref()?;
        let mut near: Vec<&CountryId> = self
            .fin()
            .nations
            .keys()
            .filter(|c| {
                *c != id
                    && self.st().opinion(id, c) >= 10
                    && (rules.adjacent(id, c) || rules.neighbourhood(id, c))
            })
            .collect();
        near.sort_by_key(|c| (-self.trade_value(content, id, c), (*c).clone()));
        near.truncate(5);
        let title = |w: &Self| {
            let from = w.roll(&format!("money-name:{}", id.0), 8) as usize;
            (0..NAMES.len())
                .map(|i| NAMES[(from + i) % NAMES.len()])
                .find(|n| !w.fin().currency_unions.iter().any(|u| u.name == *n))
                .map(str::to_string)
        };
        let mut terms = SharedMoneyTerms {
            name: title(self)?,
            partners: near.iter().map(|c| (*c).clone()).collect(),
            seat: id.clone(),
            aim: self.coin(id).target,
            votes: MoneyVotes::BySize,
            debt_limit: 60,
            entry: MoneyEntry::Market,
            into: None,
        };
        // Those with no reason to come are not asked.
        let keen = |t: &SharedMoneyTerms, c: &CountryId| {
            self.shared_money_welcome(content, id, t, c).accepted()
                || self.shared_money_wish(content, id, t, c).is_some()
        };
        let all = terms.clone();
        terms.partners.retain(|c| {
            let mut pair = all.clone();
            pair.partners = vec![c.clone()];
            keen(&pair, c)
        });
        let worth = !terms.partners.is_empty()
            && self
                .shared_money_welcome(content, id, &terms, id)
                .accepted();
        worth.then_some(terms)
    }
}
