//! What a government does once a disaster has struck: its own relief, help from abroad,
//! or silence, and what people think of it afterwards.
use super::super::views::{money_text, target_name};
use super::*;

simple_enum!(
    /// How a government answers a disaster at home.
    ReliefAnswer {
        Local => "Leave it to the provinces",
        Full => "Full national relief",
        Abroad => "Ask other countries for help",
        Hush => "Play the damage down",
    }
);
/// Days in which other governments may send help.
pub const APPEAL_DAYS: u32 = 90;
impl ReliefAnswer {
    /// Extra thousandths of the damage repaired each month.
    pub(super) fn repair(self) -> i64 {
        [0, 30, 25, 0][self as usize]
    }
    /// Money at once, in percent of the damage.
    fn price(self) -> i64 {
        [0, 12, 8, 2][self as usize]
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Local => {
                "Mayors and governors manage with what they have. Repairs take years, and people notice who did not come."
            }
            Self::Full => "Soldiers, doctors, shelters and money for rebuilding.",
            Self::Abroad => {
                "National relief, and an open appeal. Friendly governments send money and teams, which costs some prestige."
            }
            Self::Hush => {
                "The press reports a small accident. It saves face today, delays help and costs lives. If the truth comes out, trust falls further."
            }
        }
    }
}
impl World {
    /// The scale of the damage in hundredths of a percent of a year's output.
    fn loss_share(&self, content: &Content, d: &Disaster) -> i64 {
        let id = CountryId(d.holder.clone());
        if d.hazard == Hazard::Drought {
            return d.loss / 3;
        }
        let year = self.shock_sum(content, &id, 1_000_000);
        d.loss * 10_000 / year.max(1)
    }
    /// What an answer costs at once, in millions.
    pub fn relief_price(&self, content: &Content, d: &Disaster, answer: ReliefAnswer) -> i64 {
        let id = CountryId(d.holder.clone());
        if answer == ReliefAnswer::Local {
            return 0;
        }
        // Shelter and care for people, and part of the damage; never more than half a
        // percent of output.
        let share = self.loss_share(content, d) * answer.price();
        let people = (d.dead * 10 + d.homeless) / 2000 * answer.price() / 12;
        (self.shock_sum(content, &id, share) + people).min(self.shock_sum(content, &id, 5000))
    }
    /// Only governments without a free press can keep a disaster quiet.
    pub fn may_hush(&self, id: &CountryId) -> bool {
        matches!(
            self.polity(id).law(LawCategory::Speech),
            Statute::StatePress | Statute::LicensedPress
        )
    }
    /// Trust won or lost by an answer: approval at once, legitimacy for years.
    pub fn relief_trust(&self, id: &CountryId, d: &Disaster, answer: ReliefAnswer) -> (i32, i32) {
        let size = i32::from(d.size);
        // Officials who do not arrive spoil the best plan.
        let grip = self.protection_grip(id);
        match answer {
            ReliefAnswer::Local => (-size, 1 - size),
            ReliefAnswer::Full => (
                ((size - 1) * grip / 100).max(1),
                (size - 1) * (grip - 50) / 50,
            ),
            ReliefAnswer::Abroad => ((size - 1) * grip / 130, (size - 2) * (grip - 40) / 60),
            ReliefAnswer::Hush => (0, 0),
        }
    }
    /// A disaster large enough for the government to answer.
    pub(super) fn disaster_felt(&mut self, content: &Content, id: u64) {
        let d = self
            .st()
            .shocks
            .disaster(id)
            .expect("a new disaster")
            .clone();
        let place = self.disaster_place(content, &d);
        let holder = CountryId(d.holder.clone());
        let text = with_articles(&disaster_words(&d, &place));
        if self.is_power(&d.holder) {
            let own = holder == self.player;
            // The decision card that follows stops the clock by itself.
            self.event(&holder, false, text.clone());
            self.judge_readiness(&holder, &d);
            if d.answer.is_some() {
                // A drought grew worse after the government had answered.
            } else if own {
                self.shock_calls(content, &format!("shock:{id}"));
            } else {
                let answer = self.ai_relief(content, &holder, &d);
                self.answer_disaster(content, &holder, id, answer);
            }
        }
        if let Some(m) = self.st_mut().minors.get_mut(&d.holder) {
            m.stability = (m.stability - i32::from(d.size) + 1).max(0);
        }
        let today = self.day;
        if !self.is_power(&d.holder)
            && let Some(d) = self
                .st_mut()
                .shocks
                .disasters
                .iter_mut()
                .find(|x| x.id == id)
        {
            // Rich states manage alone unless very many have died.
            let asks = d.size >= 4 && (income_of(&d.holder) < 15_000 || d.dead >= 2000);
            d.appeal = asks.then_some(today);
            d.answer = Some(ReliefAnswer::Local);
        }
        let hushed = self.st().shocks.disaster(id).is_some_and(|d| d.hidden);
        if d.newsworthy() && holder != self.player && !hushed {
            self.world_news(&[], &text);
        }
        if d.hazard == Hazard::Drought && d.size >= 4 {
            let lost = self.world_harvest_lost();
            if lost >= 12 {
                self.story_market(Shock::HarvestFailure, (lost / 4 + 5).min(30), None);
            }
        }
    }
    /// People ask whether anything had been done before.
    fn judge_readiness(&mut self, id: &CountryId, d: &Disaster) {
        if d.size < 4 {
            return;
        }
        let what = main_safeguard(d.hazard);
        let (legit, text) = match d.ready {
            ..=250 => (
                -3,
                format!(
                    "People ask why the government had not prepared. {}",
                    what.failed()
                ),
            ),
            700.. => (
                2,
                format!("{} saved many lives, investigators find.", what.label()),
            ),
            _ => return,
        };
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            legit,
            720,
            &format!("{}: protection", d.hazard.label()),
        );
        let own = id == &self.player;
        if own {
            self.event(id, false, text);
        }
    }
    pub(super) fn answer_disaster(
        &mut self,
        content: &Content,
        id: &CountryId,
        disaster: u64,
        answer: ReliefAnswer,
    ) {
        let Some(d) = self.st().shocks.disaster(disaster).cloned() else {
            return;
        };
        if d.answer.is_some() || d.holder != id.0 {
            self.event(id, false, "The answer comes too late to change anything.");
            return;
        }
        let today = self.day;
        let price = self.relief_price(content, &d, answer);
        if price > 0 {
            self.strategy_spend(id, Account::Firms, price, "Disaster relief", false);
        }
        let (approval, legit) = self.relief_trust(id, &d, answer);
        self.shift_approval(id, approval);
        let reason = format!("{}: relief", d.hazard.label());
        self.group_remember(id, MemoryTopic::Legitimacy, legit, 720, &reason);
        // Without shelter, clean water and doctors more people die in the weeks after.
        let after = match answer {
            ReliefAnswer::Local => 20,
            ReliefAnswer::Hush => 35,
            _ => 4,
        };
        let later = d.dead * after / 100 + d.homeless * after / 20_000;
        self.harm_people(&d.province, later, 0);
        if let Some(r) = self
            .st_mut()
            .shocks
            .disasters
            .iter_mut()
            .find(|x| x.id == disaster)
        {
            r.answer = Some(answer);
            r.dead += later;
            r.appeal = (answer == ReliefAnswer::Abroad).then_some(today);
            r.hidden = answer == ReliefAnswer::Hush;
        }
        if answer == ReliefAnswer::Abroad {
            self.nation_mut(id).gain_prestige(-1);
        }
        let place = self.disaster_place(content, &d);
        self.event(
            id,
            false,
            format!(
                "{} in {place}: {}.",
                d.hazard.label(),
                answer.label().to_lowercase()
            ),
        );
    }
    /// How a computer-run government answers.
    fn ai_relief(&self, content: &Content, id: &CountryId, d: &Disaster) -> ReliefAnswer {
        let closed = !self.polity(id).regime.competitive();
        if closed && self.may_hush(id) && self.ai_chance(id, "hush", 30) {
            return ReliefAnswer::Hush;
        }
        let rich = self.cash_reserve(content, id, 100);
        let full = self.relief_price(content, d, ReliefAnswer::Full);
        if d.size >= 4 && (poverty(income_of(&id.0)) > 350 || rich < full) {
            ReliefAnswer::Abroad
        } else if rich >= full {
            ReliefAnswer::Full
        } else {
            ReliefAnswer::Local
        }
    }

    // ---- Help from abroad ------------------------------------------------------------

    /// What one government would give: a small share of its output, never more than a
    /// tenth of the damage.
    pub(super) fn relief_gift(&self, content: &Content, giver: &CountryId, d: &Disaster) -> i64 {
        let most = self.shock_sum(content, giver, 120);
        let need = if d.hazard == Hazard::Drought {
            let people = self.shock_people(&d.province) / 1_000_000;
            people * d.loss / 40
        } else {
            d.loss / 10
        };
        need.clamp(1, most)
    }
    pub(super) fn relief_open(&self, giver: &CountryId, d: &Disaster) -> Result<(), String> {
        if d.holder == giver.0 {
            return Err("This disaster is in your own country.".into());
        }
        if (d.appeal).is_none_or(|day| self.day.units() - day.units() > APPEAL_DAYS) {
            return Err("No help has been asked for, or it is no longer needed.".into());
        }
        if d.helpers.contains(giver) {
            return Err("You have already sent help.".into());
        }
        let to = CountryId(d.holder.clone());
        if self.is_power(&d.holder) && self.st().at_war(giver, &to) {
            return Err("You are at war with this country.".into());
        }
        Ok(())
    }
    fn relief_thanks(d: &Disaster) -> i32 {
        3 + i32::from(d.size)
    }
    pub(super) fn relief_lines(
        &self,
        content: &Content,
        _: &CountryId,
        d: &Disaster,
    ) -> Vec<String> {
        let whom = target_name(content, &d.holder);
        vec![
            if self.is_power(&d.holder) {
                format!("+{} opinion with {whom}", Self::relief_thanks(d))
            } else {
                format!("+{} influence share in {whom}", Self::relief_thanks(d))
            },
            "Repairs go faster".into(),
            "+1 prestige".into(),
        ]
    }
    pub(super) fn send_relief(
        &mut self,
        content: &Content,
        giver: &CountryId,
        disaster: u64,
        amount: i64,
    ) {
        let Some(d) = self.st().shocks.disaster(disaster).cloned() else {
            return;
        };
        let paid = self.strategy_spend(
            giver,
            Account::External,
            amount,
            "Disaster relief abroad",
            false,
        );
        let thanks = Self::relief_thanks(&d);
        let whom = target_name(content, &d.holder);
        if self.is_power(&d.holder) {
            let to = CountryId(d.holder.clone());
            self.strategy_receive(&to, paid, "Disaster relief from abroad");
            self.st_mut().shift_opinion(giver, &to, thanks);
        } else if let Some(m) = self.st_mut().minors.get_mut(&d.holder) {
            m.gain(giver, thanks);
            m.stability = (m.stability + 1).min(100);
        }
        self.nation_mut(giver).gain_prestige(1);
        if let Some(r) = self
            .st_mut()
            .shocks
            .disasters
            .iter_mut()
            .find(|x| x.id == disaster)
        {
            r.helpers.push(giver.clone());
        }
        self.event(
            giver,
            false,
            format!("{} in relief sent to {whom}.", money_text(paid)),
        );
    }
    /// Governments run by the computer hear an appeal within two weeks and answer it by
    /// goodwill and means. Each looks at it once.
    pub(super) fn relief_daily(&mut self, content: &Content) {
        let today = self.day.units();
        let open: Vec<(u64, u32)> = (self.st().shocks.disasters.iter())
            .filter_map(|d| Some((d.id, today - d.appeal?.units())))
            .filter(|(_, age)| (2..14).contains(age))
            .collect();
        if open.is_empty() {
            return;
        }
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for (disaster, age) in open {
            for (n, id) in ids.iter().enumerate() {
                if n as u32 % 12 + 2 == age && *id != self.player {
                    self.ai_send(content, id, disaster);
                }
            }
        }
    }
    fn ai_send(&mut self, content: &Content, giver: &CountryId, disaster: u64) {
        let Some(d) = self.st().shocks.disaster(disaster) else {
            return;
        };
        if d.holder == giver.0 {
            return;
        }
        let to = CountryId(d.holder.clone());
        let warm = if self.is_power(&d.holder) {
            self.st().opinion(giver, &to)
        } else {
            let m = &self.st().minors[&d.holder];
            m.influence.get(giver).copied().unwrap_or(0)
        };
        let rich = income_of(&giver.0) >= 9000;
        let odds = warm / 2 + if rich { 25 } else { 0 } + i32::from(d.size) * 3 - 15;
        if self.ai_chance(giver, &format!("relief:{disaster}"), odds)
            && self.cash_reserve(content, giver, 150) > 0
        {
            self.ai_order(
                content,
                giver,
                StrategyAction::Shock(ShockOrder::SendRelief { disaster }),
            );
        }
    }

    // ---- What was kept quiet -----------------------------------------------------------

    /// Secrets come out: sooner when they are large and officials are many.
    pub(super) fn secrets_monthly(&mut self, content: &Content) {
        let today = self.day.units();
        let kept: Vec<Disaster> = (self.st().shocks.disasters.iter())
            .filter(|d| d.hidden && today - d.day.units() <= 720)
            .cloned()
            .collect();
        for d in kept {
            let id = CountryId(d.holder.clone());
            if !self.is_power(&d.holder)
                || self.roll(&format!("secret:{}", d.id), 100) >= 3 + i32::from(d.size) * 2
            {
                continue;
            }
            if let Some(r) = self
                .st_mut()
                .shocks
                .disasters
                .iter_mut()
                .find(|x| x.id == d.id)
            {
                r.hidden = false;
            }
            let size = i32::from(d.size);
            self.shift_approval(&id, -size);
            self.group_remember(
                &id,
                MemoryTopic::Legitimacy,
                -size * 2,
                900,
                "A disaster was kept secret",
            );
            self.nation_mut(&id).gain_prestige(-2);
            let place = self.disaster_place(content, &d);
            let text = format!(
                "Reports reveal that the {} in {place} was far worse than the government admitted: about {} dead.",
                d.hazard.label().to_lowercase(),
                about(d.dead)
            );
            if d.size >= 4 || id == self.player {
                self.world_news(&[&id], &lower_first(&text));
            }
        }
    }
    pub(super) fn drought_ends(&mut self, content: &Content, id: u64) {
        let Some(d) = self.st().shocks.disaster(id).cloned() else {
            return;
        };
        let holder = CountryId(d.holder.clone());
        if holder == self.player {
            let place = self.disaster_place(content, &d);
            self.event(
                &holder,
                false,
                format!("Rain has ended the drought around {place}."),
            );
        }
    }
}
fn lower_first(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(first) = out.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    out
}
/// Nobody counts the dead of a disaster one by one: two figures are enough.
pub(super) fn about(n: i64) -> String {
    let mut step = 1;
    while n / step >= 100 {
        step *= 10;
    }
    count_text((n + step / 2) / step * step)
}
/// One sentence about what happened.
pub fn disaster_words(d: &Disaster, place: &str) -> String {
    let more = match d.places {
        0 | 1 => String::new(),
        n => format!(
            " and {} other {}",
            n - 1,
            if n == 2 { "province" } else { "provinces" }
        ),
    };
    if d.hazard == Hazard::Drought {
        let dead = if d.dead >= 1000 {
            format!(" About {} people have died of hunger.", about(d.dead))
        } else {
            String::new()
        };
        return format!(
            "{} drought around {place}{more}: {}% of the national harvest is lost.{dead}",
            d.size_word(),
            d.loss / 10
        );
    }
    let mut parts = vec![];
    if d.dead > 0 {
        parts.push(format!("about {} dead", about(d.dead)));
    }
    if d.homeless >= 1000 {
        parts.push(format!("{} homeless", count_text(d.homeless)));
    }
    if d.loss >= 10 {
        parts.push(format!("{} of damage", money_text(d.loss)));
    }
    let told = if parts.is_empty() {
        "little damage".into()
    } else {
        parts.join(", ")
    };
    format!(
        "{} {} in {place}{more}: {told}.",
        d.size_word(),
        d.hazard.label().to_lowercase()
    )
}
