//! What each of the fifteen powers cares about, and how that shapes its quarrels.
//!
//! The table is an AUTHORED GAME READING of the world of January 2000: kinds, places
//! and weights are design values. They describe what a cabinet of the time might have
//! worried about, whoever governed, and never say who is right about disputed land.
//! What an interest does today is always worked out from the current map.
use super::super::views::{name, target_name};
use super::*;

simple_enum!(InterestKind {
    SecurityZone => "Security zone",
    Rival => "Old rival",
    Lifeline => "Lifeline",
    Partner => "Close partner",
    Ambition => "Regional ambition",
});
/// Something a government will spend influence, money or nerve on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interest {
    pub power: &'static str,
    pub kind: InterestKind,
    /// 1 wished for, 2 important, 3 vital.
    pub weight: i32,
    pub title: &'static str,
    pub why: &'static str,
    /// Codes of powers or smaller states.
    pub places: &'static [&'static str],
}
pub(in crate::strategy) const fn interest(
    power: &'static str,
    kind: InterestKind,
    weight: i32,
    title: &'static str,
    why: &'static str,
    places: &'static [&'static str],
) -> Interest {
    Interest {
        power,
        kind,
        weight,
        title,
        why,
        places,
    }
}
use InterestKind::{Ambition as A, Lifeline as L, Partner as P, Rival as R, SecurityZone as Z};
#[rustfmt::skip]
static INTERESTS: [Interest; 71] = [
    interest("GBR", P, 3, "Across the Atlantic", "The closest partnership either country has.", &["USA"]),
    interest("GBR", L, 2, "Gulf shipping", "Tankers and trade pass through these ports.", &["KWT", "ARE", "OMN"]),
    interest("GBR", Z, 2, "The home waters", "No hostile power should control the nearby coast.", &["IRL", "NLD", "NOR"]),
    interest("GBR", A, 1, "Commonwealth ties", "Shared language, law and schools support close ties.", &["NGA", "KEN", "GHA", "AUS", "NZL"]),
    interest("GBR", R, 1, "Tehran", "Relations have been poor for decades.", &["IRN"]),
    interest("USA", P, 3, "Pacific partners", "Two treaty allies support the American position in Asia.", &["JPN", "KOR"]),
    interest("USA", P, 2, "Atlantic partners", "The oldest working alliance.", &["GBR", "DEU", "FRA"]),
    interest("USA", L, 3, "Gulf oil", "Gulf producers strongly influence the world oil price.", &["SAU", "KWT", "ARE", "QAT"]),
    interest("USA", R, 3, "Pyongyang", "The Korean War ended in an armistice without a peace treaty.", &["PRK"]),
    interest("USA", R, 3, "Tehran", "No embassies since 1980.", &["IRN"]),
    interest("USA", R, 2, "Havana", "The embargo dates from the early 1960s.", &["CUB"]),
    interest("USA", Z, 2, "The neighbourhood", "Migration, trade and a canal.", &["MEX", "CAN", "PAN", "GTM"]),
    interest("RUS", Z, 3, "The near abroad", "Neighbours that shared one state until 1991.", &["UKR", "BLR", "KAZ", "GEO", "MDA"]),
    interest("RUS", R, 2, "Washington", "The main rival of the Cold War.", &["USA"]),
    interest("RUS", L, 2, "The pipeline road", "Gas exports to Europe must cross neighbouring countries.", &["UKR", "DEU", "BLR"]),
    interest("RUS", P, 2, "Old friends", "Ties of religion, history and arms sales.", &["SRB", "ARM", "IND"]),
    interest("RUS", A, 1, "Central Asia", "Moscow regards the region as its own area of influence.", &["UZB", "TKM", "KGZ", "TJK"]),
    interest("CHN", A, 3, "The Taiwan Strait", "Beijing claims the island; Taipei governs it.", &["TWN"]),
    interest("CHN", Z, 2, "A quiet frontier", "Instability across the border would spread into China.", &["PRK", "MNG", "VNM", "MMR"]),
    interest("CHN", L, 2, "The southern straits", "Much of the imported fuel arrives through these waters.", &["SGP", "MYS", "IDN"]),
    interest("CHN", R, 2, "Tokyo", "The 1930s are not forgotten.", &["JPN"]),
    interest("CHN", R, 1, "New Delhi", "The two countries have never agreed on their border.", &["IND"]),
    interest("CHN", P, 2, "All-weather friends", "These governments have long worked closely with Beijing.", &["PAK", "PRK"]),
    interest("IND", Z, 3, "The subcontinent", "New Delhi seeks influence over ports and passes nearby.", &["PAK", "NPL", "BGD", "LKA", "BTN"]),
    interest("IND", R, 2, "Beijing", "The mountains were fought over in 1962.", &["CHN"]),
    interest("IND", P, 2, "Moscow", "Most of the army's equipment comes from there.", &["RUS"]),
    interest("IND", L, 2, "Oil across the sea", "A growing economy that produces too little oil of its own.", &["SAU", "IRN", "ARE"]),
    interest("IND", A, 1, "The ocean", "These islands lie on important shipping routes.", &["MDV", "LKA", "MUS", "SYC"]),
    interest("JPN", P, 3, "The American guarantee", "Security since 1951 rests on it.", &["USA"]),
    interest("JPN", R, 3, "Pyongyang", "A test missile crossed the islands in 1998.", &["PRK"]),
    interest("JPN", R, 1, "Beijing", "Trade is growing, but political trust is low.", &["CHN"]),
    interest("JPN", L, 3, "Tanker routes", "Almost every barrel arrives by sea.", &["SAU", "ARE", "IDN", "MYS", "SGP"]),
    interest("JPN", Z, 2, "The nearest shores", "Trouble there would directly affect Japan.", &["KOR", "TWN"]),
    interest("DEU", P, 3, "Paris", "Cooperation between the two countries leads the European Union.", &["FRA"]),
    interest("DEU", P, 2, "Washington", "American protection has been central since the Cold War.", &["USA"]),
    interest("DEU", L, 2, "Eastern gas", "Industry depends on long-term gas contracts.", &["RUS", "NOR"]),
    interest("DEU", Z, 2, "The eastern neighbours", "Stable neighbours protect Germany's eastern border.", &["POL", "CZE", "AUT"]),
    interest("DEU", A, 1, "The middle of Europe", "German firms invest heavily in the region.", &["HUN", "SVK", "SVN", "HRV"]),
    interest("FRA", P, 3, "Berlin", "Cooperation between the two countries leads the European Union.", &["DEU"]),
    interest("FRA", Z, 2, "The neighbours", "Open borders need friendly capitals.", &["BEL", "ESP", "ITA", "CHE"]),
    interest("FRA", L, 2, "Gas and uranium", "Uranium feeds the reactors, and Algeria supplies gas.", &["DZA", "NER"]),
    interest("FRA", A, 2, "The French-speaking south", "Military, cultural and economic ties remain close.", &["SEN", "CIV", "GAB", "CMR", "MAR"]),
    interest("BRA", A, 2, "A voice for the south", "Brazil is the largest country in South America.", &["ARG", "VEN", "PER", "COL"]),
    interest("BRA", Z, 2, "The river basin", "Shared rivers, shared dams, open borders.", &["PRY", "URY", "BOL"]),
    interest("BRA", L, 1, "Pipeline gas", "New power stations need it.", &["BOL"]),
    interest("BRA", P, 1, "Across the South Atlantic", "Two large southern democracies.", &["ZAF"]),
    interest("ZAF", Z, 2, "The neighbours", "Instability there drives people to cross the border.", &["ZWE", "MOZ", "LSO", "SWZ", "NAM", "BWA"]),
    interest("ZAF", A, 2, "An African peace", "Pretoria wants African wars settled by Africans.", &["COD", "AGO", "BDI", "ZMB"]),
    interest("ZAF", P, 1, "Friends of the struggle", "Cuba supported the struggle against apartheid.", &["CUB"]),
    interest("ZAF", L, 1, "Imported oil", "Refineries need a steady supplier.", &["SAU", "NGA"]),
    interest("SAU", R, 3, "Tehran", "Both governments seek to lead the region.", &["IRN"]),
    interest("SAU", P, 3, "Washington", "Oil supplies are exchanged for military protection.", &["USA"]),
    interest("SAU", Z, 3, "The peninsula", "No hostile force should gain a base on the peninsula.", &["KWT", "BHR", "QAT", "YEM"]),
    interest("SAU", L, 2, "The way out", "Every barrel leaves through a narrow strait.", &["OMN", "ARE", "EGY"]),
    interest("SAU", A, 1, "The faithful", "Saudi money supports mosques and schools abroad.", &["PAK", "LBN", "SDN"]),
    interest("IRN", R, 3, "Washington", "Opposition to the United States dates from the revolution.", &["USA"]),
    interest("IRN", R, 3, "Riyadh", "Both governments seek to lead the region.", &["SAU"]),
    interest("IRN", Z, 3, "The western border", "Eight years of war came across it.", &["IRQ", "AFG"]),
    interest("IRN", P, 2, "Friends to the west", "These governments stayed on good terms with Iran.", &["SYR", "LBN"]),
    interest("IRN", L, 2, "The strait", "Much of the world's oil passes through the strait.", &["OMN", "ARE"]),
    interest("CUB", R, 3, "Washington", "The United States maintains an embargo on Cuba.", &["USA"]),
    interest("CUB", L, 2, "Oil on credit", "The loss of Soviet oil caused severe power cuts.", &["VEN", "RUS"]),
    interest("CUB", P, 1, "Pretoria", "Soldiers sent to Angola are still remembered there.", &["ZAF"]),
    interest("CUB", A, 1, "Doctors abroad", "Cuban doctors build goodwill in poorer countries.", &["HTI", "NIC", "BOL"]),
    interest("PRK", R, 3, "Washington", "The Korean War ended in an armistice without a peace treaty.", &["USA"]),
    interest("PRK", R, 2, "Tokyo", "The occupation before 1945 is taught to every child.", &["JPN"]),
    interest("PRK", L, 3, "Food and fuel from Beijing", "No other country supplies as much.", &["CHN"]),
    interest("PRK", A, 3, "The peninsula", "Pyongyang and Seoul each claim to speak for all of it.", &["KOR"]),
    interest("MMR", L, 2, "Buyers next door", "Neighbouring countries buy most of the gas and timber.", &["THA", "CHN"]),
    interest("MMR", Z, 2, "Troubled borders", "Armed groups move both ways.", &["THA", "BGD", "LAO"]),
    interest("MMR", R, 1, "London", "London criticises military rule and calls for democracy.", &["GBR"]),
];

fn all_interests() -> impl Iterator<Item = &'static Interest> {
    INTERESTS
        .iter()
        .chain(power_kits().iter().flat_map(|k| k.interests))
}
/// The interests of one power in the order of the list. They never change, so they are
/// sorted by power once.
fn listed_interests(power: &str) -> &'static [&'static Interest] {
    static BY_POWER: std::sync::LazyLock<BTreeMap<&str, Vec<&Interest>>> =
        std::sync::LazyLock::new(|| {
            let mut map: BTreeMap<&str, Vec<&Interest>> = BTreeMap::new();
            for i in all_interests() {
                map.entry(i.power).or_default().push(i);
            }
            map
        });
    BY_POWER.get(power).map_or(&[], Vec::as_slice)
}
/// Everything one power cares about, vital things first.
pub fn interests_of(power: &CountryId) -> Vec<&'static Interest> {
    let mut list = listed_interests(&power.0).to_vec();
    list.sort_by_key(|i| std::cmp::Reverse(i.weight));
    list
}
/// How much a power cares about a country, 0 through 3. Rivals do not count.
pub fn interest_in(power: &CountryId, code: &str) -> i32 {
    listed_interests(&power.0)
        .iter()
        .filter(|i| i.kind != R && i.places.contains(&code))
        .map(|i| i.weight)
        .max()
        .unwrap_or(0)
}
fn weight_of(power: &CountryId, kind: InterestKind, code: &str) -> i32 {
    listed_interests(&power.0)
        .iter()
        .filter(|i| i.kind == kind && i.places.contains(&code))
        .map(|i| i.weight)
        .max()
        .unwrap_or(0)
}
simple_enum!(
    /// Where an interest stands today.
    InterestStanding { Safe => "Safe", Open => "Open", Pressed => "Under pressure" }
);

impl World {
    /// Weight of an old rivalry on either side. Friendship buries it.
    pub(super) fn old_rivalry(&self, a: &CountryId, b: &CountryId) -> i32 {
        let state = self.st();
        if state.has_pact(a, b, Pact::Alliance) || state.opinion(a, b) >= 50 {
            return 0;
        }
        weight_of(a, R, &b.0).max(weight_of(b, R, &a.0))
    }
    /// Whether two powers without a common border have a reason of their own to fight:
    /// a serious old rivalry, or an open dispute that is vital to both. Poor relations and
    /// public criticism (a rivalry of weight 1), or a dispute in which one of them only
    /// supports somebody else, feed sanctions, crises and proxy quarrels, not wars.
    /// Patronage too close to home is answered with demands and influence, not with a war
    /// across a continent.
    pub(in crate::strategy) fn lasting_quarrel(&self, id: &CountryId, other: &CountryId) -> bool {
        self.old_rivalry(id, other) >= 2
            || self
                .opposed_over(id, other)
                .iter()
                .any(|(f, _, mine, theirs)| !f.is_settled() && *mine.min(theirs) >= 3)
    }
    /// What two powers gain from each other beyond any one quarrel.
    pub(super) fn partnership(&self, a: &CountryId, b: &CountryId) -> i32 {
        let either = |kind| weight_of(a, kind, &b.0).max(weight_of(b, kind, &a.0));
        4 * either(P) + 2 * either(L)
    }
    /// How far `other` has settled into places `id` counts as its own security.
    pub(super) fn intrusion(&self, id: &CountryId, other: &CountryId) -> Option<(String, i32)> {
        listed_interests(&id.0)
            .iter()
            .filter(|i| matches!(i.kind, Z | A) && i.weight >= 2)
            .flat_map(|i| i.places.iter().map(move |p| (*p, i.weight)))
            .filter_map(|(code, weight)| {
                let share = self.share_in(other, code);
                let holds = self
                    .st()
                    .minors
                    .get(code)
                    .is_some_and(|m| m.sphere.as_ref() == Some(other));
                (share >= 30).then(|| (code.to_string(), weight * if holds { 3 } else { 2 }))
            })
            .max_by_key(|(code, v)| (*v, std::cmp::Reverse(code.clone())))
    }
    /// Lasting pulls between two powers that come from what each of them wants.
    pub(super) fn interest_opinion(&self, a: &CountryId, b: &CountryId) -> Vec<(String, i32)> {
        let mut parts = vec![];
        let rivalry = self.old_rivalry(a, b);
        if rivalry > 0 {
            parts.push(("An old rivalry".to_string(), -3 * rivalry));
        }
        let partner = weight_of(a, P, &b.0).max(weight_of(b, P, &a.0));
        if partner > 0 {
            parts.push(("Close partners by interest".to_string(), 3 * partner));
        }
        let need = weight_of(a, L, &b.0).max(weight_of(b, L, &a.0));
        if need > 0 {
            parts.push(("One supplies what the other needs".to_string(), 2 * need));
        }
        if !self.st().has_pact(a, b, Pact::Alliance) {
            let intruded = [self.intrusion(a, b), self.intrusion(b, a)];
            let v: i32 = intruded.into_iter().flatten().map(|(_, v)| v).sum();
            if v > 0 {
                parts.push(("Influence too close to home".to_string(), -v.min(12)));
            }
        }
        parts
    }
    /// What two powers could really fight about, with its weight. Nothing here means
    /// that a war between them would puzzle everyone.
    pub fn quarrel_parts(
        &self,
        content: &Content,
        id: &CountryId,
        other: &CountryId,
    ) -> Vec<(String, i32)> {
        if self.strategy.is_none() || id == other {
            return vec![];
        }
        let mut parts = vec![];
        let rivalry = self.old_rivalry(id, other);
        if rivalry > 0 {
            parts.push(("An old rivalry".to_string(), 7 * rivalry));
        }
        if let Some((code, v)) = self.intrusion(id, other)
            && !self.st().has_pact(id, other, Pact::Alliance)
        {
            let place = target_name(content, &code);
            parts.push((format!("{place}: too close to home"), 2 * v));
        }
        for (f, d, mine, theirs) in self.opposed_over(id, other) {
            if !f.is_settled() {
                parts.push((d.name.to_string(), f.heat * mine.min(theirs) / 10));
            }
        }
        if self.sc().is_rival(id, other) || self.sc().is_rival(other, id) {
            parts.push(("Declared rivalry".to_string(), 8));
        }
        if content
            .strategy
            .as_ref()
            .is_some_and(|r| r.adjacent(id, other))
        {
            parts.push(("A long common border".to_string(), 6));
        }
        let garrison = self
            .th()
            .held_by(other)
            .any(|(code, h)| !h.annexed && interest_in(id, code) > 0);
        if garrison {
            parts.push(("Their soldiers in a state you care about".to_string(), 20));
        }
        parts
    }
    pub fn quarrel(&self, content: &Content, id: &CountryId, other: &CountryId) -> i32 {
        self.quarrel_parts(content, id, other)
            .iter()
            .map(|p| p.1)
            .sum()
    }
    /// How two governments' interests speak for or against an alliance.
    pub(in crate::strategy) fn alliance_interest(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        a: &mut Acceptance,
    ) {
        a.add(
            "What they have learned to expect of you",
            (self.trust(target, actor) / 5).clamp(-12, 12),
        );
        let partner = weight_of(actor, P, &target.0).max(weight_of(target, P, &actor.0));
        a.add("Close partners by interest", 4 * partner);
        a.add("An old rivalry", -8 * self.old_rivalry(actor, target));
        let clash: i32 = self
            .opposed_over(actor, target)
            .iter()
            .filter(|o| !o.0.is_settled())
            .map(|o| 4 * o.2.min(o.3))
            .sum();
        a.add("Opposite sides in a dispute", -clash.min(16));
        // Far apart, with no common enemy, there is little to be allied for.
        let threat = self.others(actor).iter().any(|c| {
            c != target && self.st().opinion(actor, c) <= -25 && self.st().opinion(target, c) <= -25
        });
        if partner == 0 && !threat {
            a.add("Little to defend together", -12);
        }
        if !self.can_reach(content, actor, target, target)
            && !self.can_reach(content, target, actor, actor)
        {
            a.add("Too far apart to help each other", -15);
        }
    }
    /// Pull towards the claimant (positive) or the target of a crisis.
    pub(super) fn interest_leaning(
        &self,
        content: &Content,
        id: &CountryId,
        claimant: &CountryId,
        target: &CountryId,
    ) -> i32 {
        let pull = |x: &CountryId| {
            4 * weight_of(id, P, &x.0) + 2 * weight_of(id, L, &x.0)
                - self.quarrel(content, id, x).min(24) / 2
        };
        (pull(claimant) - pull(target)).clamp(-20, 20)
    }
    /// Taking sides in a crisis may mean going to war, so a cabinet needs an army that
    /// can get there and, to help an accuser, a quarrel of its own. Two are a crowd.
    pub(super) fn would_back(
        &self,
        content: &Content,
        c: &Crisis,
        id: &CountryId,
        claimant: bool,
    ) -> bool {
        self.can_reach(content, id, &c.claimant, &c.target)
            && c.backers(claimant).len() < 2
            && (!claimant
                || c.backers(claimant).is_empty() && self.quarrel(content, id, &c.target) >= 8)
    }
    /// Where an interest stands today and why, in one short line.
    pub fn interest_standing(
        &self,
        content: &Content,
        interest: &Interest,
    ) -> (InterestStanding, String) {
        use InterestStanding as S;
        let me = CountryId(interest.power.into());
        let state = self.st();
        let mut worst: Option<(S, i32, String)> = None;
        let mut note = |s: S, v: i32, text: String| {
            if worst.as_ref().is_none_or(|w| (s, v) > (w.0, w.1)) {
                worst = Some((s, v, text));
            }
        };
        for code in interest.places {
            let other = CountryId((*code).into());
            let place = target_name(content, code);
            if state.nations.contains_key(&other) {
                let v = state.opinion(&me, &other);
                if state.at_war(&me, &other) {
                    note(S::Pressed, 200, format!("At war with {place}"));
                } else if interest.kind == R {
                    let at = match v {
                        ..=-25 => S::Pressed,
                        -24..=20 => S::Open,
                        _ => S::Safe,
                    };
                    note(at, -v, format!("Relations with {place} stand at {v:+}"));
                } else if state.has_pact(&me, &other, Pact::Alliance) {
                    note(S::Safe, 0, format!("Allied with {place}"));
                } else {
                    let at = match v {
                        ..=-10 => S::Pressed,
                        -9..=34 => S::Open,
                        _ => S::Safe,
                    };
                    note(at, -v, format!("Relations with {place} stand at {v:+}"));
                }
                continue;
            }
            let Some(m) = state.minors.get(*code) else {
                continue;
            };
            let rival = m
                .influence
                .iter()
                .filter(|(c, v)| **c != me && **v >= 30 && state.opinion(&me, c) < 15)
                .max_by_key(|(c, v)| (**v, (*c).clone()));
            if m.sphere.as_ref() == Some(&me) {
                note(S::Safe, 0, format!("{place} follows your lead"));
            } else if let Some((c, v)) = rival {
                note(
                    S::Pressed,
                    *v,
                    format!("{} holds {v}% of {place}", name(content, c)),
                );
            } else {
                note(S::Open, 0, format!("Nobody unfriendly leads in {place}"));
            }
        }
        worst.map_or((S::Open, String::new()), |(s, _, text)| (s, text))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_power_has_interests_in_places_that_exist() {
        let content = Content::grand_strategy_bundled().unwrap();
        let rules = content.strategy.as_ref().unwrap();
        for n in &rules.nations {
            let own = interests_of(&n.country);
            assert!(
                (3..=8).contains(&own.len()),
                "{}: {}",
                n.country.0,
                own.len()
            );
            for i in own {
                assert!((1..=3).contains(&i.weight));
                for p in i.places {
                    assert!(*p != i.power, "{} wants itself", i.power);
                    let known =
                        rules.minor(p).is_some() || rules.nation(&CountryId((*p).into())).is_some();
                    assert!(known, "{p}");
                }
            }
        }
        assert_eq!(
            // Countries of the larger pack have theirs too.
            all_interests()
                .filter(|i| rules.nation(&CountryId(i.power.into())).is_some())
                .count(),
            rules
                .nations
                .iter()
                .map(|n| interests_of(&n.country).len())
                .sum::<usize>()
        );
    }

    /// Governments used to cross the world to fight over nothing in particular.
    #[test]
    fn only_lasting_quarrels_reach_across_the_world() {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
        let quarrel = |a: &str, b: &str| {
            let (a, b) = (CountryId(a.into()), CountryId(b.into()));
            assert_eq!(world.lasting_quarrel(&a, &b), world.lasting_quarrel(&b, &a));
            world.lasting_quarrel(&a, &b)
        };
        assert!(quarrel("USA", "IRN") && quarrel("USA", "PRK") && quarrel("SAU", "IRN"));
        assert!(!quarrel("RUS", "SAU") && !quarrel("RUS", "ZAF") && !quarrel("FRA", "PRK"));
        assert!(!quarrel("CHN", "SAU") && !quarrel("IND", "SAU") && !quarrel("RUS", "BRA"));
        // Poor relations and criticism are no reason to cross an ocean with an army.
        assert!(!quarrel("GBR", "IRN") && !quarrel("GBR", "MMR"));
    }
}
