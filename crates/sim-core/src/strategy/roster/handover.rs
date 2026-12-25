//! Governments elected in 1999 that take office in the first weeks of the campaign.
//! The vote lies before the start, so the date is a fact and not a forecast. A coup, a
//! new constitution or another election before that day cancels it.
use super::*;

/// The party of each incoming head of government.
const WINNERS: [(&str, &str); 2] = [
    ("GTM", "Guatemalan Republican Front"),
    ("URY", "Colorado Party"),
];

/// Who leads the second government of a country whose successor was elected already.
pub(in crate::strategy) fn president_elect(
    id: &CountryId,
    government: u32,
) -> Option<&'static str> {
    let known = government == 2 && WINNERS.iter().any(|(c, _)| *c == id.0);
    known
        .then(|| world::incoming(&id.0))?
        .map(|next| next.executive)
}

impl World {
    pub(in crate::strategy) fn hand_over_office(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> Result<(), String> {
        let Some((code, winner)) = WINNERS.iter().find(|(c, _)| *c == id.0) else {
            return Ok(());
        };
        let Some(next) = world::incoming(code).filter(|_| self.is_dual(code)) else {
            return Ok(());
        };
        if self.day.units() != next.day
            || self.countries[id].government_number.0 != 1
            || !self.polity(id).regime.competitive()
        {
            return Ok(());
        }
        // The table names a list with its leading party in brackets.
        let party = |name: &str| {
            let list = power_kit(code)?.parties.iter();
            list.filter(|p| name.contains(p.name.trim_start_matches("Guatemalan ")))
                .map(|p| PartyId(p.profile.party.into()))
                .next()
        };
        let shares: Vec<(PartyId, i64)> = (next.seats.iter())
            .filter_map(|(name, share)| Some((party(name)?, *share)))
            .collect();
        let Some(lead) = party(winner).filter(|_| !shares.is_empty()) else {
            return Ok(());
        };
        self.seat_houses(id, next.house_seats, &shares);
        self.share_seats(id);
        let partners = self.natural_allies(id, &lead);
        self.install_government(content, id, &lead, partners)?;
        self.record_politics(
            id,
            true,
            format!(
                "{} takes office after the election of 1999. The new chamber sits.",
                next.executive
            ),
        );
        Ok(())
    }
}
