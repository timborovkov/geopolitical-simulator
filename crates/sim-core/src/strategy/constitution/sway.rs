//! Real elections on unequal terms: what a governing party gains from controlling the
//! press, public money, offices and police. The votes are still counted as they fall.
use super::*;

impl World {
    /// Advantages of the party in power, in tenths of a percent of the vote.
    pub fn sway_reasons(&self, id: &CountryId) -> Reasons {
        let Some(b) = self.basic_law(id) else {
            return vec![];
        };
        let p = self.polity(id);
        if !p.regime.competitive() {
            return vec![];
        }
        let rule = |c| p.law(c);
        let mut out: Reasons = vec![
            (
                "Friendly press".into(),
                match rule(LawCategory::Speech) {
                    Statute::StatePress => 60,
                    Statute::LicensedPress => 30,
                    _ => 0,
                } + if b.has(Provision::SpeechProtected) {
                    0
                } else {
                    12
                },
            ),
            (
                "Public money for the campaign".into(),
                (650 - b.capacity.honesty).max(0) / 12,
            ),
            (
                "Officials who campaign".into(),
                (600 - b.capacity.courts).max(0) / 15,
            ),
            (
                "Pressure on opponents".into(),
                match rule(LawCategory::Policing) {
                    Statute::SecretPolice => 40,
                    Statute::Gendarmerie => 8,
                    _ => 0,
                } + if b.has(Provision::AssemblyProtected) {
                    0
                } else {
                    15
                },
            ),
        ];
        out.retain(|(_, v)| *v != 0);
        let sum: i32 = out.iter().map(|(_, v)| v).sum();
        // Television cannot hide empty shelves: help fades as the government fails.
        let approval = self.countries[id].approval;
        let kept = (30 + (approval - 25) * 7 / 2).clamp(30, 100);
        if kept < 100 && sum > 0 {
            out.push(("People no longer believe it".into(), sum * kept / 100 - sum));
        }
        out
    }
    pub fn sway(&self, id: &CountryId) -> i32 {
        self.sway_reasons(id).iter().map(|(_, v)| v).sum()
    }
    /// The first day's advantage is already part of the opening support, so only the
    /// difference counts. A party that loses office loses the whole of it.
    pub(in crate::strategy) fn sway_support(&self, id: &CountryId, party: &PartyId) -> i32 {
        let Some(b) = self.basic_law(id) else {
            return 0;
        };
        let now = if &self.countries[id].ruling_party == party {
            self.sway(id)
        } else {
            0
        };
        let first = b
            .first_sway
            .as_ref()
            .filter(|(x, _)| x == party)
            .map_or(0, |(_, v)| *v);
        now - first
    }
    /// Remember who governed on unequal terms when the campaign began.
    pub(in crate::strategy) fn note_first_sway(&mut self, ids: &[CountryId]) {
        for id in ids {
            if self.charter(id).first_sway.is_none() {
                let party = self.countries[id].ruling_party.clone();
                let sway = self.sway(id);
                self.charter_mut(id).first_sway = Some((party, sway));
            }
        }
    }
}
