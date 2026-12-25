//! How long a term lasts, and what a government gains and loses by lengthening its own.
use super::*;

/// Legitimacy lost by a government that postpones the vote on itself.
const OWN_TERM_COST: i32 = -10;

impl Provision {
    /// Years between regular votes; `None` where the text names no term.
    pub fn term_years(self) -> Option<u16> {
        Some(match self {
            Self::TermThree => 3,
            Self::TermFour => 4,
            Self::TermFive => 5,
            Self::TermSix => 6,
            Self::TermSeven => 7,
            _ => return None,
        })
    }
    pub(in crate::strategy) fn term_of(years: u16) -> Self {
        match years {
            0..=3 => Self::TermThree,
            4 => Self::TermFour,
            5 => Self::TermFive,
            6 => Self::TermSix,
            _ => Self::TermSeven,
        }
    }
}
/// The office whose term the constitution sets: a president who is elected apart from
/// parliament, otherwise parliament.
pub(in crate::strategy) fn term_office(id: &CountryId, regime: &Regime) -> ElectedOffice {
    if matches!(regime, Regime::Presidential | Regime::SemiPresidential)
        || id.0 == "IRN" && *regime == Regime::Theocracy
        || *regime == Regime::Personalist && term_of_a_president(id)
    {
        ElectedOffice::Presidency
    } else {
        ElectedOffice::Lower
    }
}
/// Presidents of the tables in the last term their constitution allowed on 1 January 2000,
/// after a first full one: elected in 1993 and 1999 (Central African Republic), 1991 and
/// 1996 (Zambia, Sao Tome and Principe), 1992 and 1997 (Mali), 1994 and 1999 (Malawi,
/// Namibia, whose president also had an earlier term that was not counted).
const SECOND_TERM: &str = "CAF MLI MWI NAM STP ZMB";
/// Days a president of the tables had served by 1 January 2000, from the date of the next
/// vote; `None` where another office leads the government.
pub(in crate::strategy) fn served_before_2000(id: &CountryId, years: u16) -> Option<u32> {
    let kit = power_kit(&id.0).filter(|k| world_plans().iter().any(|p| p.code == k.code))?;
    let term = kit
        .terms
        .iter()
        .find(|t| t.office == ElectedOffice::Presidency)?;
    if !kit.facts.office.starts_with("President") || term.first == NO_DATE {
        return None;
    }
    let (year, month, day) = term.first;
    let next = crate::CivilDate::new(year, month, day)
        .and_then(crate::CivilDate::campaign_day)
        .ok()?;
    let full = u32::from(years) * 1461 / 4;
    let earlier = if SECOND_TERM.split(' ').any(|c| c == id.0) {
        full
    } else {
        0
    };
    Some(full.saturating_sub(next.units()) + earlier)
}
impl World {
    /// Years the constitution gives an office, if it says anything about it.
    pub(in crate::strategy) fn written_term(
        &self,
        id: &CountryId,
        office: ElectedOffice,
    ) -> Option<u16> {
        let b = self.basic_law(id)?;
        (term_office(id, &self.polity(id).regime) == office)
            .then(|| b.provision(Article::TermLength).term_years())
            .flatten()
    }
    /// The next vote as it stands and as a longer term would move it. A shorter term counts
    /// from the next vote on, and so does a longer one once the campaign has begun.
    pub fn postponed_vote(
        &self,
        id: &CountryId,
        to: Provision,
    ) -> Option<(CampaignDay, CampaignDay)> {
        let p = self.politics_of(id)?;
        let office = term_office(id, &p.regime);
        let more = to
            .term_years()?
            .checked_sub(self.written_term(id, office)?)
            .filter(|y| *y > 0)?;
        let e = &p.elections;
        if e.campaign
            .as_ref()
            .is_some_and(|c| c.offices.contains(&office))
        {
            return None;
        }
        let now = e.next(office)?;
        let last = CampaignDay::new(crate::MAX_DAY + 1460);
        let then = years_after(now, more).min(last);
        (then > now).then_some((now, then))
    }
    /// Whether an elected government would postpone the vote on itself.
    pub(in crate::strategy) fn own_term(&self, id: &CountryId, to: Provision) -> bool {
        self.polity(id).regime.competitive() && self.postponed_vote(id, to).is_some()
    }
    /// A national reform that shortens the presidency writes the new term into the
    /// constitution, so that text and electoral calendar agree.
    pub(in crate::strategy) fn focus_sets_term(
        &mut self,
        content: &Content,
        id: &CountryId,
        focus: &str,
    ) {
        let long = self
            .written_term(id, ElectedOffice::Presidency)
            .is_some_and(|years| years > 5);
        if focus == "fra_quinquennat" && long {
            self.settle_amendment(content, id, Provision::TermFive, AmendRoute::Regular);
        }
    }
    /// Called before the article is written, while the old term still stands.
    pub(in crate::strategy) fn postpone_vote(&mut self, id: &CountryId, to: Provision) {
        let Some((now, then)) = self.postponed_vote(id, to) else {
            return;
        };
        let resented = self.own_term(id, to);
        let office = term_office(id, &self.polity(id).regime);
        if self.deciding_office(id) == Some(office) {
            self.countries.get_mut(id).expect("country").next_election = Some(then);
            self.sync_calendar(id);
        } else {
            let e = &mut self.polity_mut(id).elections;
            for c in e.calendar.iter_mut().filter(|c| c.office == office) {
                c.day = then;
            }
            e.calendar.sort_by_key(|c| (c.day, c.office));
        }
        if resented {
            let why = "The government lengthened its own term";
            self.group_remember(id, MemoryTopic::Legitimacy, OWN_TERM_COST, 1460, why);
            self.group_remember(id, MemoryTopic::Unrest, 5, 540, why);
            for kind in [GroupKind::Civic, GroupKind::Professionals] {
                self.group_remember(id, MemoryTopic::Group(kind), -8, 1095, why);
            }
            self.world_opinion(id, -3);
        }
        self.record_politics(
            id,
            true,
            format!(
                "The term becomes longer. The vote due on {} is now due on {}.",
                spelled(now),
                spelled(then)
            ),
        );
    }
    /// What an own longer term means, for the forecast.
    pub(in crate::strategy) fn tenure_lines(&self, id: &CountryId, to: Provision) -> Vec<String> {
        let Some((now, then)) = self.postponed_vote(id, to) else {
            return if to.article() == Article::TermLength {
                vec!["Counts from the next vote on".into()]
            } else {
                vec![]
            };
        };
        let mut out = vec![format!(
            "The vote due on {} moves to {}",
            spelled(now),
            spelled(then)
        )];
        if self.own_term(id, to) {
            out.push(format!(
                "{} legitimacy for 4 years: the government lengthens its own term",
                format!("{OWN_TERM_COST}").replace('-', "−")
            ));
        }
        out
    }
    /// Who objects to a law that breaks the constitution, for the forecast.
    pub(in crate::strategy) fn conflict_lines(&self, id: &CountryId, law: Statute) -> Vec<String> {
        let Some(article) = self.law_conflict(id, law) else {
            return vec![];
        };
        let who = [
            GroupKind::Civic,
            GroupKind::Professionals,
            GroupKind::CivilService,
        ];
        let who: Vec<String> = who.iter().map(|k| k.label().to_lowercase()).collect();
        let courts = self.conflict_risk(id, law);
        vec![
            format!(
                "Against the constitution: {}, {}",
                article.article().label().to_lowercase(),
                article.label().to_lowercase()
            ),
            format!("Objections to the breach from {}", who.join(", ")),
            "−6 legitimacy for 3 years if it comes into force".into(),
            if courts > 0 {
                format!("{courts}% risk that judges take it up")
            } else {
                "No court is able to stop it".into()
            },
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(player: &str) -> (Content, World, CountryId) {
        let content = Content::grand_strategy_bundled().unwrap();
        let me = CountryId(player.into());
        let world = World::new(&content, me.clone(), 7).unwrap();
        (content, world, me)
    }
    #[test]
    fn a_longer_term_postpones_the_vote_and_costs_trust() {
        let (content, mut world, me) = campaign("DEU");
        let before = world.countries[&me].next_election.unwrap();
        let to = Provision::TermFive;
        assert!(world.tenure_lines(&me, to)[1].starts_with("−10 legitimacy"));
        let stage = &world.amendment_road(&me, AmendRoute::Regular)[1];
        let why = world.amendment_reasons(&me, to, stage, 0);
        assert!(why.iter().any(|(l, v)| l.contains("own term") && *v < 0));
        let trust = |w: &World| -> i32 {
            let list = w.legitimacy_reasons(&me);
            list.iter().map(|(_, v)| v).sum()
        };
        let trusted = trust(&world);
        world.settle_amendment(&content, &me, to, AmendRoute::Regular);
        let after = world.countries[&me].next_election.unwrap();
        assert_eq!(after, years_after(before, 1));
        let office = world.deciding_office(&me).unwrap();
        assert_eq!(world.polity(&me).elections.next(office), Some(after));
        assert_eq!(world.next_term(&me), Some(years_after(world.day, 5)));
        assert!(trust(&world) < trusted);
        world.validate(&content).unwrap();
    }
    #[test]
    fn a_shorter_term_counts_from_the_next_vote() {
        let (content, mut world, me) = campaign("FRA");
        let office = ElectedOffice::Presidency;
        let before = world.polity(&me).elections.next(office);
        assert_eq!(world.written_term(&me, office), Some(7));
        world.settle_amendment(&content, &me, Provision::TermFive, AmendRoute::Regular);
        assert_eq!(world.polity(&me).elections.next(office), before);
        assert_eq!(world.written_term(&me, office), Some(5));
        // Parliament keeps its own calendar where a president is elected.
        assert_eq!(world.written_term(&me, ElectedOffice::Lower), None);
    }
    #[test]
    fn the_five_year_reform_is_written_into_the_french_constitution() {
        let (content, mut world, me) = campaign("FRA");
        world.focus_complete(&content, &me, "fra_quinquennat");
        assert_eq!(
            world.provision(&me, Article::TermLength),
            Provision::TermFive
        );
        assert_eq!(world.written_term(&me, ElectedOffice::Presidency), Some(5));
    }
    #[test]
    fn terms_served_before_the_campaign_count() {
        let served = |code: &str, years| served_before_2000(&CountryId(code.into()), years);
        // Mali voted in 1992 and 1997: one full term and more than half of the second.
        let mali = served("MLI", 5).unwrap();
        assert!((1826 + 800..1826 + 1100).contains(&mali), "{mali}");
        // Bolivia's president took office in 1997 and is in the first term.
        let bolivia = served("BOL", 5).unwrap();
        assert!((800..1100).contains(&bolivia), "{bolivia}");
        // Parliaments decide elsewhere, and the first countries keep their own record.
        assert_eq!(served("SWE", 4), None);
        assert_eq!(served("USA", 4), None);
        assert_eq!(served("POL", 5), None);
    }
    #[test]
    fn a_breach_by_law_is_announced_beforehand() {
        let (_, world, me) = campaign("USA");
        let lines = world.conflict_lines(&me, Statute::StatePress);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[1].contains("civic"), "{lines:?}");
        assert!(world.conflict_lines(&me, Statute::FreePress).is_empty());
    }
}
