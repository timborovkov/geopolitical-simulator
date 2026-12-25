//! Regional elections: a barometer between national votes.
//!
//! They use the same regional votes as every other count. Winning a region gives a
//! party local machinery and a little credit; losing one unsettles the government.
//! Which regions exist and what they are worth is authored for play.
use super::*;

/// Largest vote in each region for a set of parties, without any campaign.
pub(super) fn opening_regions(id: &CountryId, p: &Polity) -> Vec<PartyId> {
    if !p.regime.competitive() {
        return vec![];
    }
    (0..party_data::regions(&id.0).len())
        .filter_map(|r| {
            elections::region_votes(id, p, r)
                .into_iter()
                .filter(|(party, _)| party != &others(id))
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                .map(|(party, _)| party)
        })
        .collect()
}
impl World {
    /// Regions run by the parties in government, out of all regions.
    pub fn regional_balance(&self, id: &CountryId) -> (i32, i32) {
        let coalition = &self.countries[id].coalition;
        self.elections_of(id).map_or((0, 0), |e| {
            let held = e.regions_held.iter().filter(|p| coalition.contains(p));
            (held.count() as i32, e.regions_held.len() as i32)
        })
    }
    pub(super) fn hold_regional(&mut self, content: &Content, id: &CountryId) {
        let areas = self.vote_regions(id);
        let ruling = self.countries[id].ruling_party.clone();
        let loose = others(id);
        let (before, _) = self.regional_balance(id);
        let mut winners = vec![];
        let mut sums: BTreeMap<PartyId, i64> = BTreeMap::new();
        for (r, area) in areas.iter().enumerate() {
            let mut votes = self.regional_vote(id, r);
            let sitting = self.polity(id).elections.regions_held.get(r).cloned();
            for (party, v) in &mut votes {
                let luck = self.roll(&format!("local:{r}:{}", party.0), 17) - 8;
                // A warning to the capital, and a bonus for a familiar face.
                let bias = if *party == ruling { -7 } else { 0 }
                    + if sitting.as_ref() == Some(&*party) {
                        4
                    } else {
                        0
                    };
                *v = *v * i64::from(100 + luck + bias) / 100;
            }
            elections::normalise(&mut votes);
            for (party, v) in &votes {
                *sums.entry(party.clone()).or_default() += v * i64::from(area.weight);
            }
            if let Some((party, v)) = votes
                .into_iter()
                .filter(|(party, _)| party != &loose)
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            {
                winners.push((party, (v / 10) as i32));
            }
        }
        let mut votes: Vec<(PartyId, i32)> = sums
            .into_iter()
            .filter(|(party, _)| party != &loose)
            .map(|(party, v)| (party, (v / 1_000) as i32))
            .collect();
        votes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let Some((winner, _)) = votes.first().cloned() else {
            return;
        };
        let turnout = (self.expected_turnout(id) - 18).clamp(15, 90);
        let day = self.day;
        self.polity_mut(id).elections.regions_held =
            winners.iter().map(|(party, _)| party.clone()).collect();
        self.publish_result(
            content,
            id,
            ElectionResult {
                day,
                office: ElectedOffice::Regional,
                turnout,
                votes,
                before: vec![],
                after: vec![],
                regions: winners,
                exit_poll: vec![],
                winner,
                decider: None,
                trusted: true,
            },
        );
        // The night reads as a verdict on the government.
        let (now, all) = self.regional_balance(id);
        let change = now - before;
        let x = self.own_party_mut(id);
        x.cohesion = (x.cohesion + (3 * change).clamp(-9, 6)).clamp(0, 100);
        x.appeal = (x.appeal + (2 * change).clamp(-6, 4)).clamp(10, 90);
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.legislative_support = (c.legislative_support + (2 * change).clamp(-6, 4)).clamp(0, 100);
        let verdict = match change {
            0 => "as before".to_string(),
            1.. => format!("{change} more than before"),
            _ => format!("{} fewer than before", -change),
        };
        self.record_politics(
            id,
            true,
            format!("Regional elections: the government holds {now} of {all} regions, {verdict}."),
        );
    }
}
