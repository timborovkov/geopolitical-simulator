//! Market shocks with their warnings, and work on the building sites.
use super::*;

simple_enum!(
    /// A shock to the world market, announced before it bites.
    Shock {
        OilSqueeze => "Oil squeeze", GasSqueeze => "Gas squeeze", MineClosures => "Mine closures",
        ChipShortage => "Chip shortage", HarvestFailure => "Harvest failure",
        TechBoom => "Technology boom", BuildingBoom => "Building boom",
        HealthScare => "Health scare", CreditSqueeze => "Credit squeeze",
        BumperHarvest => "Bumper harvest",
    }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MarketEvent {
    pub shock: Shock,
    /// The region whose output fails; absent for shocks to demand.
    pub region: Option<String>,
    /// Percent at full strength.
    pub strength: i32,
    pub warned: CampaignDay,
    pub starts: CampaignDay,
    pub ends: CampaignDay,
}
impl MarketEvent {
    /// Strength today in thousandths: it builds over a month and fades over two.
    pub fn bite(&self, day: CampaignDay) -> i64 {
        let (now, from, to) = (day.units(), self.starts.units(), self.ends.units());
        if now < from || now >= to {
            return 0;
        }
        let rise = i64::from((now - from).min(30)) * 1000 / 30;
        let fall = i64::from((to - now).min(60)) * 1000 / 60;
        rise.min(fall)
    }
}
impl Shock {
    /// Goods whose supply (true) or demand (false) moves, and by how much of the
    /// event's strength in percent; negative shrinks.
    pub fn touches(self) -> &'static [(Good, bool, i64)] {
        use Good::*;
        match self {
            Self::OilSqueeze => &[(Oil, true, -100)],
            Self::GasSqueeze => &[(Gas, true, -100)],
            Self::MineClosures => &[(Metals, true, -100), (Coal, true, -60)],
            Self::ChipShortage => &[(Electronics, true, -100)],
            Self::HarvestFailure => &[(Grain, true, -100)],
            Self::BumperHarvest => &[(Grain, true, 100)],
            Self::TechBoom => &[(Electronics, false, 100), (Services, false, 100)],
            Self::BuildingBoom => &[
                (Steel, false, 100),
                (Metals, false, 70),
                (Machinery, false, 60),
            ],
            Self::HealthScare => &[(Pharma, false, 100)],
            Self::CreditSqueeze => &[
                (Vehicles, false, -100),
                (Machinery, false, -90),
                (Consumer, false, -50),
                (Steel, false, -70),
                (Electronics, false, -60),
            ],
        }
    }
}
impl Shock {
    pub fn advice(self) -> &'static str {
        match self {
            Self::OilSqueeze | Self::GasSqueeze | Self::HarvestFailure => {
                "Fill the reserves while it is cheap."
            }
            Self::MineClosures => "Steel and machinery will be affected next.",
            Self::ChipShortage => "Electronics and other goods that need chips will be delayed.",
            Self::TechBoom => "Good news for whoever makes electronics and software.",
            Self::BuildingBoom => "Demand for steel and metals will rise.",
            Self::HealthScare => "Medicine labs will be busy.",
            Self::CreditSqueeze => "Buyers will put off large purchases.",
            Self::BumperHarvest => "Grain will be cheap.",
        }
    }
}
impl World {
    pub(super) fn draw_market_event(&mut self, content: &Content) {
        let today = self.day.units();
        let market = &self.st().industry;
        if today < 150
            || !market.events.is_empty()
            || market.last_event.is_some_and(|d| today - d.units() < 270)
            || self.roll("market:chance", 100) >= 16
        {
            return;
        }
        let shock = Shock::ALL[self.roll("market:shock", Shock::ALL.len() as i32) as usize];
        let supply = shock.touches().iter().find(|(_, s, _)| *s);
        let region = supply.and_then(|(good, _, _)| {
            let mut regions: Vec<(i64, String)> = content
                .strategy
                .as_ref()?
                .regions
                .keys()
                .map(|r| (region_share(content, r, *good), r.clone()))
                .filter(|(share, _)| *share >= 100_000)
                .collect();
            regions.sort_by(|a, b| b.cmp(a));
            let pick = self.roll("market:region", regions.len().min(3) as i32) as usize;
            regions.into_iter().nth(pick).map(|r| r.1)
        });
        let strength = if region.is_some() {
            60 + self.roll("market:size", 31)
        } else {
            16 + self.roll("market:size", 11)
        };
        let starts = today + 45 + self.roll("market:notice", 46) as u32;
        let ends = starts + 180 + self.roll("market:length", 241) as u32;
        let event = MarketEvent {
            shock,
            region: region.clone(),
            strength,
            warned: self.day,
            starts: CampaignDay::new(starts),
            ends: CampaignDay::new(ends),
        };
        let place = region.map_or(String::new(), |r| {
            let label = content
                .strategy
                .as_ref()
                .and_then(|s| s.regions.get(&r).cloned())
                .unwrap_or(r);
            format!(" in {label}")
        });
        let notice = format!(
            "Market warning: {}{place} expected around {}. {}",
            shock.label().to_lowercase(),
            spelled(event.starts),
            shock.advice()
        );
        self.st_mut().industry.events.push(event);
        self.world_news(&[], &notice);
    }
    pub(super) fn step_market_events(&mut self) {
        let day = self.day;
        let events = self.st().industry.events.clone();
        for e in &events {
            if e.starts == day {
                self.world_news(
                    &[],
                    &format!("Markets: the {} has begun.", e.shock.label().to_lowercase()),
                );
            }
            if e.ends <= day {
                self.world_news(
                    &[],
                    &format!("Markets: the {} is over.", e.shock.label().to_lowercase()),
                );
                self.st_mut().industry.last_event = Some(day);
            }
        }
        self.st_mut().industry.events.retain(|e| e.ends > day);
    }

    // ---- Construction ----------------------------------------------------------

    pub(super) fn step_works(&mut self, ids: &[CountryId]) {
        for id in ids {
            let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
            let crews = n.crews as usize;
            let mut finished = vec![];
            for w in n.works.iter_mut().take(crews) {
                w.done += 1;
                if w.done >= w.days {
                    finished.push(*w);
                }
            }
            if finished.is_empty() {
                continue;
            }
            n.works.retain(|w| w.done < w.days);
            for w in &finished {
                match w.kind {
                    WorksKind::Expand { good } => {
                        n.levels[good.index()] = (n.levels[good.index()] + 1).min(200);
                    }
                    WorksKind::Modernise { good, method } => n.methods[good.index()] = method,
                    WorksKind::Crew => n.crews = (n.crews + 1).min(MAX_CREWS),
                }
            }
            if id == &self.player {
                for w in finished {
                    self.event(
                        id,
                        false,
                        format!("Construction complete: {}.", w.kind.title()),
                    );
                }
            }
        }
    }
}
