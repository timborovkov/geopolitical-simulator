//! What an uprising that reaches the capital, or the table, does to a government. The
//! change of regime itself is the one every revolution goes through.
use super::*;

impl World {
    /// The rebels win: the government falls as in any other revolution.
    pub(in crate::strategy) fn rebels_take_power(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let clout = p.clout();
        let leader = p
            .groups
            .iter()
            .filter(|g| !matches!(g.kind, GroupKind::Security | GroupKind::CivilService))
            .max_by_key(|g| {
                (
                    clout[g.kind as usize] * (100 - g.mood),
                    std::cmp::Reverse(g.kind),
                )
            })
            .map_or(GroupKind::Civic, |g| g.kind);
        self.polity_mut(id).upheaval = Some(Upheaval {
            kind: UpheavalKind::Revolution,
            leader,
            started: day,
            deadline: day,
            answers: vec![],
        });
        self.fall(content, id, false);
    }
    /// A share of power for those who took up arms against it.
    pub(in crate::strategy) fn rebels_join_politics(&mut self, id: &CountryId) {
        let p = self.polity_mut(id);
        p.unrest = (p.unrest - 15).max(0);
        p.legitimacy = (p.legitimacy - 4).max(0);
        self.group_remember(id, MemoryTopic::Unrest, -20, 720, "Peace at home");
        if self.polity(id).regime.competitive() {
            self.call_early_election(id);
        }
    }
}
