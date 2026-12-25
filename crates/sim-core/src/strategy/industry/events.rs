//! Market shocks with their warnings. What happens in the campaign brings them, never dice.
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
            }
        }
        self.st_mut().industry.events.retain(|e| e.ends > day);
    }
}
