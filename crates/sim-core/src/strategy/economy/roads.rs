//! Market access: what roads, railways and lorries of a province can carry between its buildings
//! and the market.
use super::*;

/// How much of the business of others one level of railways and haulage carries. AUTHORED.
pub const ECO_CARRIES: i64 = 3;

impl EcoKind {
    /// Buildings that sell to the whole market need roads; shops, housing and schools serve the
    /// people around them.
    pub fn needs_roads(&self) -> bool {
        self.main < ECO_GOODS && eco_table().local[self.main].is_none()
    }
    pub fn is_road(&self) -> bool {
        self.id == "haulage"
    }
}
impl EcoPlace {
    fn sizes(&self, which: fn(&EcoKind) -> bool) -> i64 {
        let some = self.buildings.iter().filter(|b| !b.is_informal());
        some.filter(|b| which(b.info())).map(|b| b.size).sum()
    }
    /// Hundredths of levels that need roads, and those the province can serve.
    pub fn traffic(&self) -> (i64, i64) {
        (
            self.sizes(EcoKind::needs_roads),
            self.roads + ECO_CARRIES * self.sizes(EcoKind::is_road),
        )
    }
    /// Thousandths of their goods that buildings get to the market and from it.
    pub fn access(&self) -> i64 {
        self.access_after(0)
    }
    /// The same if there were so many thousandths more buildings.
    pub fn access_after(&self, more: i64) -> i64 {
        let (used, room) = self.traffic();
        let used = used * (1000 + more) / 1000;
        if used <= room {
            return 1000;
        }
        eco_part(room, 1000, used)
    }
    /// Every province opens with room to spare: from a tenth where infrastructure is poorest to
    /// four tenths where it is best. AUTHORED.
    pub(super) fn open_roads(&mut self, infrastructure: i64) {
        let (used, carried) = self.traffic();
        let room = eco_part(used, 1100 + infrastructure.clamp(0, 100) * 3, 1000);
        self.roads = (room + 1 - carried).max(0);
    }
}
