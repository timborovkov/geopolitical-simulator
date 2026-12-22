//! Counter-intelligence at home: signs of foreign work, investigations and sweeps.
use super::*;

/// Signs that another government is at work in the country. Signs can mislead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Threat {
    pub suspect: CountryId,
    /// 1 faint, 2 clear, 3 strong.
    pub signs: i32,
}
impl Threat {
    pub fn word(&self) -> &'static str {
        match self.signs {
            ..2 => "Faint signs",
            2 => "Clear signs",
            _ => "Strong signs",
        }
    }
}
pub const INQUIRY_DAYS: u32 = 60;
pub const SWEEP_REST_DAYS: u32 = 240;

impl World {
    /// Who seems to be spying here, most evident first. The list is what the service
    /// believes: quiet networks stay off it, and innocent governments can be on it.
    pub fn home_threats(&self, id: &CountryId) -> Vec<Threat> {
        if self.strategy.is_none() {
            return vec![];
        }
        let skill = self.branch_level(id, ServiceBranch::CounterIntelligence);
        let watch = self.counter_intelligence(id);
        let season = self.day.units() / 90;
        let mut list: Vec<Threat> = self
            .others(id)
            .into_iter()
            .filter_map(|c| {
                let traces = self.network(&c, id).map_or(0, |n| n.strength);
                let noise = self.fixed_draw(&format!("signs:{}:{}:{season}", id.0, c.0), 30);
                let seen = if traces > 0 {
                    traces / 2 + 10 * watch + skill / 3 + noise - 45
                } else if self.st().opinion(id, &c) < -10 && noise >= 28 {
                    // Somebody has been seen with the wrong kind of visitor.
                    1
                } else {
                    0
                };
                (seen > 0).then(|| Threat {
                    suspect: c,
                    signs: (1 + seen / 18).min(3),
                })
            })
            .collect();
        list.sort_by_key(|t| (std::cmp::Reverse(t.signs), t.suspect.clone()));
        list
    }
    /// Programmes somebody is asking odd questions about.
    pub fn odd_questions(&self, id: &CountryId) -> Vec<Programme> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let skill = self.branch_level(id, ServiceBranch::CounterIntelligence);
        let mut list: Vec<Programme> = state
            .statecraft
            .operations
            .iter()
            .filter(|o| &o.target == id)
            .filter(|o| {
                let key = format!("noticed:{}:{}", o.owner.0, o.started.units());
                self.fixed_draw(&key, 100) < skill * 2 / 3
            })
            .filter_map(|o| Programme::ALL.iter().copied().find(|p| p.guards(o.kind)))
            .collect();
        list.sort();
        list.dedup();
        list
    }
    /// The chance that an inquiry finds a real traitor, if there is one.
    pub fn inquiry_chance(&self, id: &CountryId) -> i32 {
        (35 + (self.branch_level(id, ServiceBranch::CounterIntelligence) - 45)
            + 6 * self.counter_intelligence(id))
        .clamp(15, 85)
    }
    pub(super) fn home_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &IntelligenceOrder,
    ) -> Result<Quote, String> {
        let s = self.service(actor).ok_or("There is no service to lead.")?;
        let mut q = Quote::default();
        match order {
            IntelligenceOrder::Investigate => {
                if let Some(day) = s.inquiry {
                    return Err(format!(
                        "An investigation already reports on {}.",
                        spelled(day)
                    ));
                }
                q.influence = 10;
                q.days = Some(INQUIRY_DAYS);
                q.lines = vec![
                    format!(
                        "{}% chance of finding a traitor, if you have one",
                        self.inquiry_chance(actor)
                    ),
                    "It may also point at somebody innocent. You decide what follows".into(),
                ];
            }
            IntelligenceOrder::Sweep => {
                if let Some(day) = s.sweep_after.filter(|d| *d > self.day) {
                    return Err(format!(
                        "The last sweep is too recent. Wait until {}.",
                        spelled(day)
                    ));
                }
                q.influence = 12;
                q.lines = vec![
                    "Every foreign network here loses about 15 strength".into(),
                    "Even odds of finding each listening post".into(),
                    if self.is_competitive(content, actor) {
                        "−2 approval, and doors broken down that a committee will ask about".into()
                    } else {
                        "−1 approval; +3 unrest".into()
                    },
                ];
            }
            _ => return Err("Not an order for the spy hunters.".into()),
        }
        Ok(q)
    }
    pub(super) fn sweep(&mut self, content: &Content, id: &CountryId) {
        let open = self.is_competitive(content, id);
        let after = self.in_days(SWEEP_REST_DAYS);
        let s = self.service_mut(id);
        s.sweep_after = Some(after);
        s.abuse = (s.abuse + if open { 18 } else { 6 }).min(100);
        self.shift_approval(id, if open { -2 } else { -1 });
        if !open && let Some(p) = self.st_mut().politics.countries.get_mut(id) {
            p.unrest = (p.unrest + 3).min(100);
        }
        let mut hit = 0;
        for c in self.others(id) {
            if self.network(&c, id).is_some() {
                let by = 10 + self.roll(&format!("sweep:{}:{}", id.0, c.0), 11);
                self.shift_network(&c, id, -by);
                hit += 1;
                if c == self.player {
                    let text = format!(
                        "A sweep in {} costs your network {by} strength.",
                        name(content, id)
                    );
                    self.event(&c, false, text);
                }
            }
            if self.has_asset(AssetKind::Tap, &c, id)
                && self.roll(&format!("sweep-tap:{}:{}", id.0, c.0), 100) < 50
            {
                self.drop_asset(AssetKind::Tap, &c, id);
                self.shift_trust(id, &c, -5);
            }
        }
        self.event(
            id,
            false,
            match hit {
                0 => "The sweep ends. It has frightened a good many innocent people.".to_owned(),
                1 => "The sweep ends. One foreign network is badly shaken.".into(),
                n => format!("The sweep ends. {n} foreign networks are badly shaken."),
            },
        );
    }
    /// A real leak at home: an insider, or an officer who works for somebody else.
    pub(super) fn leak(&self, id: &CountryId) -> Option<(CountryId, Option<u64>)> {
        let e = self.esp();
        e.assets
            .iter()
            .find(|a| a.kind == AssetKind::Insider && &a.target == id)
            .map(|a| (a.owner.clone(), None))
            .or_else(|| {
                e.officers
                    .iter()
                    .find(|o| &o.owner == id && o.turned_by.is_some())
                    .and_then(|o| Some((o.turned_by.clone()?, Some(o.id))))
            })
    }
    /// The traitor is gone; the government behind it is known.
    pub(super) fn plug_leak(&mut self, content: &Content, id: &CountryId, open: bool) -> bool {
        let Some((by, officer)) = self.leak(id) else {
            return false;
        };
        match officer {
            Some(o) => self.esp_mut().officers.retain(|x| x.id != o),
            None => self.drop_asset(AssetKind::Insider, &by, id),
        }
        self.add_case(id, &by, CaseKind::Insider, 45);
        self.shift_trust(id, &by, -8);
        let (me, them) = (name(content, id), name(content, &by));
        if open {
            self.incident(&by, id, "A traitor on their payroll", -10);
            self.add_infamy(&by, 2, &format!("An insider unmasked in {me}"));
            self.world_news(
                &[id, &by],
                &format!("{me} convicts an official who worked for {them}."),
            );
        } else {
            self.event(id, false, format!("The leak is closed. It ran to {them}."));
            let own = by == self.player;
            self.event(&by, own, format!("Your insider in {me} has fallen silent."));
        }
        true
    }
}
