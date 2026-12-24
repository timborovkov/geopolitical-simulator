//! Proof that one government holds against another. The part of the game that decides
//! grounds for war reads it through [`World::espionage_case`].
use super::*;

simple_enum!(CaseKind {
    CaughtAgents => "Agents caught in the act",
    Insider => "An insider on their payroll",
    ForgedPapers => "Papers that prove their guilt",
});
/// One file of evidence.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EspionageCase {
    /// The government that can lay it on the table.
    pub holder: CountryId,
    pub against: CountryId,
    pub kind: CaseKind,
    /// How convincing it is, 0 through 100.
    pub weight: i32,
    pub day: CampaignDay,
    /// After this day nobody listens any more.
    pub until: CampaignDay,
}
impl EspionageCase {
    /// False papers may be unmasked, which hurts the holder instead.
    pub fn forged(&self) -> bool {
        self.kind == CaseKind::ForgedPapers
    }
}
pub(super) const MAX_CASES: usize = 60;
const CASE_DAYS: u32 = 720;

impl World {
    /// The strongest proof of hostile covert work that `holder` has on `against`,
    /// real or forged. `None` when there is nothing fresh enough to show.
    pub fn espionage_case(
        &self,
        holder: &CountryId,
        against: &CountryId,
    ) -> Option<&EspionageCase> {
        self.strategy
            .as_ref()?
            .statecraft
            .espionage
            .cases
            .iter()
            .filter(|c| &c.holder == holder && &c.against == against)
            .max_by_key(|c| (c.weight, c.until, c.kind))
    }
    /// File proof; a newer file of the same kind replaces the old one.
    pub(in crate::strategy) fn add_case(
        &mut self,
        holder: &CountryId,
        against: &CountryId,
        kind: CaseKind,
        weight: i32,
    ) {
        if holder == against {
            return;
        }
        let (day, until) = (self.day, self.in_days(CASE_DAYS));
        let list = &mut self.esp_mut().cases;
        list.retain(|c| !(&c.holder == holder && &c.against == against && c.kind == kind));
        if list.len() >= MAX_CASES {
            list.remove(0);
        }
        list.push(EspionageCase {
            holder: holder.clone(),
            against: against.clone(),
            kind,
            weight,
            day,
            until,
        });
    }
    /// Forged papers do not stay believed for ever.
    pub(super) fn review_cases(&mut self, content: &Content) {
        let forged: Vec<EspionageCase> = self
            .esp()
            .cases
            .iter()
            .filter(|c| c.forged())
            .cloned()
            .collect();
        for c in forged {
            let eyes = self.branch_level(&c.against, ServiceBranch::Analysis);
            let key = format!("unmasked:{}:{}", c.holder.0, c.against.0);
            if self.roll(&key, 100) >= 2 + (eyes - 45).max(0) / 12 {
                continue;
            }
            self.esp_mut().cases.retain(|x| x != &c);
            self.add_infamy(&c.holder, 6, "Forged papers unmasked");
            self.add_infamy(&c.against, -3, "Cleared of a false charge");
            self.incident(&c.holder, &c.against, "Forged papers", -10);
            self.shift_trust(&c.against, &c.holder, -10);
            self.world_news(
                &[&c.holder, &c.against],
                &format!(
                    "Papers that {} held against {} turn out to be forged.",
                    name(content, &c.holder),
                    name(content, &c.against)
                ),
            );
        }
    }
}
