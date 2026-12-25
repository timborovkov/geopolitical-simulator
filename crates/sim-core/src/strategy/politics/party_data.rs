//! Authored party positions, regions and election calendars.
//!
//! Positions, vote bases, regional leanings and strongholds are invented game values.
//! Regions are broad groupings made up for play, not electoral districts. Opening
//! election dates are those fixed, or the latest ones allowed, by the law in force on
//! 1 January 2000 (`docs/start-of-2000.md`). Calling a vote early is a choice of the
//! campaign, and so is changing the law.
use super::*;

pub(in crate::strategy) struct Profile {
    pub party: &'static str,
    /// -100 left to 100 right on the economy.
    pub economy: i32,
    /// -100 liberal to 100 traditional on society and order.
    pub society: i32,
    /// Tenths of a percent of the vote in an ordinary year.
    pub base: i32,
}
pub(in crate::strategy) const fn profile(
    party: &'static str,
    economy: i32,
    society: i32,
    base: i32,
) -> Profile {
    Profile {
        party,
        economy,
        society,
        base,
    }
}
static PROFILES: [Profile; 34] = [
    profile("GBR:labour", -20, -10, 420),
    profile("GBR:conservative", 40, 35, 330),
    profile("GBR:libdem", -5, -40, 170),
    profile("USA:democratic", -15, -30, 480),
    profile("USA:republican", 40, 40, 480),
    profile("FRA:ps", -35, -30, 390),
    profile("FRA:rpr", 35, 35, 360),
    profile("FRA:udf", 20, 5, 140),
    profile("DEU:spd", -25, -20, 390),
    profile("DEU:greens", -20, -60, 75),
    profile("DEU:cdu", 30, 30, 385),
    profile("DEU:fdp", 50, -20, 70),
    profile("RUS:unity", 15, 40, 380),
    profile("RUS:cprf", -70, 30, 260),
    profile("RUS:fatherland", -5, 15, 180),
    profile("IND:bjp", 30, 45, 400),
    profile("IND:inc", -20, -5, 360),
    profile("IND:cpi", -60, -10, 90),
    profile("JPN:ldp", 30, 30, 410),
    profile("JPN:dpj", -5, -20, 290),
    profile("JPN:jcp", -60, -20, 110),
    profile("BRA:psdb", 20, -5, 370),
    profile("BRA:pt", -45, -25, 290),
    profile("BRA:pmdb", 5, 10, 180),
    profile("ZAF:anc", -25, -5, 600),
    profile("ZAF:dp", 35, -10, 170),
    profile("ZAF:ifp", 15, 45, 120),
    profile("SAU:royal", 10, 80, 700),
    profile("IRN:clerical", 0, 65, 420),
    profile("IRN:reform", -5, -30, 430),
    profile("CHN:cpc", -30, 40, 700),
    profile("CUB:pcc", -80, 20, 700),
    profile("PRK:wpk", -90, 70, 700),
    profile("MMR:spdc", -20, 60, 700),
];
pub(in crate::strategy) fn has_party_profile(party: &str) -> bool {
    PROFILES.iter().any(|p| p.party == party) || kit_party(party).is_some()
}
pub(super) fn profile_of(party: &str) -> &'static Profile {
    static PLAIN: Profile = profile("", 0, 0, 300);
    PROFILES
        .iter()
        .find(|p| p.party == party)
        .or_else(|| kit_party(party).map(|p| &p.profile))
        .unwrap_or(&PLAIN)
}

/// A broad part of a country with its own political colour.
#[derive(Debug, PartialEq, Eq)]
pub struct VoteRegion {
    pub name: &'static str,
    /// Percent of the electorate; a country's regions add up to 100.
    pub weight: i32,
    pub economy: i32,
    pub society: i32,
    /// Percent added to or taken from the vote of parties at home (or lost) here.
    pub strong: &'static [(&'static str, i32)],
}
pub(in crate::strategy) const fn part(
    name: &'static str,
    weight: i32,
    economy: i32,
    society: i32,
    strong: &'static [(&'static str, i32)],
) -> VoteRegion {
    VoteRegion {
        name,
        weight,
        economy,
        society,
        strong,
    }
}
pub(super) fn regions(country: &str) -> &'static [VoteRegion] {
    macro_rules! parts {
        ($($row:expr),* $(,)?) => {{ static P: &[VoteRegion] = &[$($row),*]; P }};
    }
    if let Some(kit) = power_kit(country) {
        return kit.regions;
    }
    match country {
        "GBR" => parts![
            part(
                "Scotland and Wales",
                14,
                -30,
                -10,
                &[("GBR:labour", 15), ("GBR:conservative", -40)]
            ),
            part("Northern England", 25, -25, 5, &[("GBR:labour", 15)]),
            part("Midlands", 16, 5, 10, &[]),
            part("London", 13, 0, -35, &[]),
            part(
                "Southern England",
                32,
                25,
                10,
                &[("GBR:conservative", 20), ("GBR:libdem", 15)]
            ),
        ],
        "USA" => parts![
            part("Northeast", 19, -20, -30, &[]),
            part("Midwest", 23, -5, 0, &[]),
            part("South", 36, 15, 25, &[]),
            part("Mountains and Plains", 8, 30, 25, &[]),
            part("Pacific coast", 14, -15, -35, &[]),
        ],
        "FRA" => parts![
            part("Paris region", 19, 10, -20, &[]),
            part("North and East", 24, -10, 25, &[]),
            part("West", 20, 0, -5, &[("FRA:udf", 25)]),
            part("South-west", 14, -25, -15, &[("FRA:ps", 10)]),
            part("South-east", 23, 20, 25, &[]),
        ],
        "DEU" => parts![
            part("North", 17, -10, -10, &[("DEU:spd", 10)]),
            part("Rhine and Ruhr", 27, -10, 0, &[]),
            part(
                "East",
                19,
                -30,
                10,
                &[("DEU:fdp", -30), ("DEU:greens", -35)]
            ),
            part(
                "South-west",
                20,
                20,
                5,
                &[("DEU:fdp", 25), ("DEU:greens", 15)]
            ),
            part("Bavaria", 17, 15, 25, &[("DEU:cdu", 20)]),
        ],
        "RUS" => parts![
            part(
                "Moscow and St Petersburg",
                13,
                25,
                -30,
                &[("RUS:fatherland", 60)]
            ),
            part("Central Russia", 27, -25, 15, &[("RUS:cprf", 15)]),
            part("Volga and Urals", 29, 0, 5, &[]),
            part("Southern Russia", 15, -25, 30, &[("RUS:cprf", 15)]),
            part("Siberia and Far East", 16, 0, 10, &[("RUS:unity", 15)]),
        ],
        "IND" => parts![
            part("Northern plains", 38, 0, 25, &[]),
            part("West", 17, 30, 20, &[("IND:bjp", 15)]),
            part("South", 23, 0, -15, &[("IND:bjp", -35), ("IND:inc", 15)]),
            part("East", 22, -30, -10, &[("IND:cpi", 130), ("IND:bjp", -15)]),
        ],
        "JPN" => parts![
            part("Hokkaido and Tohoku", 12, -10, 20, &[]),
            part("Greater Tokyo", 31, 5, -30, &[("JPN:dpj", 15)]),
            part("Central Japan", 18, 10, 10, &[]),
            part("Kansai", 18, -5, -10, &[("JPN:jcp", 30)]),
            part("West and Kyushu", 21, 5, 30, &[("JPN:ldp", 10)]),
        ],
        "BRA" => parts![
            part("South-east", 43, 10, -10, &[("BRA:psdb", 10)]),
            part("South", 15, 5, 0, &[("BRA:pt", 10)]),
            part("North-east", 27, -25, 20, &[("BRA:pmdb", 20)]),
            part("North", 8, -5, 15, &[]),
            part("Centre-west", 7, 25, 20, &[]),
        ],
        "ZAF" => parts![
            part("Gauteng", 22, 10, -20, &[]),
            part(
                "KwaZulu-Natal",
                20,
                0,
                25,
                &[("ZAF:ifp", 220), ("ZAF:anc", -25)]
            ),
            part(
                "Western Cape",
                11,
                25,
                -15,
                &[("ZAF:dp", 100), ("ZAF:anc", -30)]
            ),
            part("Eastern Cape", 16, -30, 0, &[("ZAF:anc", 15)]),
            part("Interior and north", 31, -15, 10, &[("ZAF:anc", 10)]),
        ],
        "IRN" => parts![
            part("Tehran", 20, 0, -40, &[]),
            part("Central plateau", 25, 0, 25, &[]),
            part("North-west", 20, 0, -5, &[]),
            part("North-east", 20, 0, 25, &[]),
            part("South-west", 15, -20, 0, &[]),
        ],
        "CHN" => parts![
            part("Northern provinces", 27, -20, 15, &[]),
            part("Coast", 34, 25, -20, &[]),
            part("Central provinces", 24, -10, 10, &[]),
            part("Western provinces", 15, -15, 5, &[]),
        ],
        _ => parts![
            part("Capital", 24, 10, -30, &[]),
            part("Industrial towns", 26, -25, -5, &[]),
            part("Countryside", 34, 0, 25, &[]),
            part("Coast and borders", 16, 10, 5, &[]),
        ],
    }
}

/// No vote has been announced; it comes when the system of rule changes.
pub(in crate::strategy) const NO_DATE: (u16, u8, u8) = (0, 0, 0);
/// One line of the opening calendar: which office, first date, years between votes.
pub(in crate::strategy) struct Term {
    pub office: ElectedOffice,
    pub first: (u16, u8, u8),
    pub years: u16,
    /// Percent of the seats filled at each vote.
    pub share: i32,
}
pub(in crate::strategy) const fn term(
    office: ElectedOffice,
    first: (u16, u8, u8),
    years: u16,
    share: i32,
) -> Term {
    Term {
        office,
        first,
        years,
        share,
    }
}
/// The calendar of a country. Offices a system does not have are skipped at run time.
/// Regional dates follow nationwide local or governors' elections where there were any;
/// for Germany, Russia and India, whose regions vote at different times, they are authored.
pub(super) fn terms(country: &str) -> &'static [Term] {
    use ElectedOffice::*;
    macro_rules! terms {
        ($($row:expr),* $(,)?) => {{ static T: &[Term] = &[$($row),*]; T }};
    }
    if let Some(kit) = power_kit(country) {
        return kit.terms;
    }
    match country {
        "GBR" => terms![
            // Five years from the first sitting, 7 May 1997, and the days a campaign takes.
            term(Lower, (2002, 5, 30), 5, 100),
            term(Regional, (2000, 5, 4), 4, 100),
        ],
        "USA" => terms![
            term(Presidency, (2000, 11, 7), 4, 100),
            term(Lower, (2000, 11, 7), 2, 100),
            term(Upper, (2000, 11, 7), 2, 33),
            term(Regional, (2002, 11, 5), 4, 100),
        ],
        "FRA" => terms![
            term(Presidency, (2002, 5, 5), 7, 100),
            // The Assembly's powers end on the first Tuesday of April.
            term(Lower, (2002, 3, 24), 5, 100),
            term(Upper, (2001, 9, 23), 3, 33),
            term(Regional, (2001, 3, 18), 6, 100),
        ],
        "DEU" => terms![
            term(Lower, (2002, 9, 22), 4, 100),
            // State governments change one by one between federal elections.
            term(Upper, (2001, 3, 25), 2, 40),
            term(Regional, (2000, 9, 24), 4, 100),
        ],
        "RUS" => terms![
            term(Presidency, (2000, 3, 26), 4, 100),
            term(Lower, (2003, 12, 7), 4, 100),
            term(Upper, (2002, 1, 1), 4, 100),
            term(Regional, (2002, 9, 8), 4, 100),
        ],
        "IND" => terms![
            term(Lower, (2004, 10, 3), 5, 100),
            term(Upper, (2002, 4, 2), 2, 33),
            term(Regional, (2002, 2, 24), 5, 100),
        ],
        "JPN" => terms![
            term(Lower, (2000, 10, 15), 4, 100),
            term(Upper, (2001, 7, 29), 3, 50),
            term(Regional, (2003, 4, 13), 4, 100),
        ],
        "BRA" => terms![
            term(Presidency, (2002, 10, 27), 4, 100),
            term(Lower, (2002, 10, 27), 4, 100),
            term(Upper, (2002, 10, 27), 4, 50),
            term(Regional, (2000, 10, 1), 4, 100),
        ],
        "ZAF" => terms![
            term(Lower, (2004, 6, 2), 5, 100),
            term(Upper, (2004, 6, 2), 5, 100),
            term(Regional, (2000, 12, 5), 5, 100),
        ],
        "CHN" => terms![
            term(Circle, (2002, 9, 12), 5, 100),
            term(Lower, (2003, 3, 5), 5, 100),
        ],
        "IRN" => terms![
            term(Lower, (2000, 2, 18), 4, 100),
            term(Presidency, (2001, 6, 8), 4, 100),
            term(Circle, (2002, 9, 3), 4, 100),
        ],
        "CUB" => terms![
            term(Circle, (2002, 10, 8), 5, 100),
            term(Lower, (2003, 1, 11), 5, 100),
        ],
        "PRK" => terms![
            term(Circle, (2001, 9, 9), 3, 100),
            term(Lower, (2003, 8, 3), 5, 100),
        ],
        "SAU" => terms![
            term(Lower, (2001, 5, 24), 4, 100),
            term(Circle, (2001, 10, 20), 4, 100),
        ],
        _ => terms![
            term(Circle, (2001, 11, 10), 2, 100),
            term(Lower, (2003, 6, 1), 4, 100),
            term(Presidency, (2003, 6, 1), 4, 100),
        ],
    }
}
/// Names for parties born during the campaign: left, centre, right, green, protest.
pub(super) const NEW_NAMES: [[&str; 5]; 5] = [
    [
        "People's Alliance",
        "Social Solidarity",
        "Workers' Voice",
        "Common Future",
        "Popular Front for Renewal",
    ],
    [
        "New Centre",
        "Citizens' Union",
        "Democratic Renewal",
        "Third Way League",
        "Reform and Reason",
    ],
    [
        "National Renewal",
        "Homeland League",
        "Order and Enterprise",
        "Conservative Alliance",
        "Heritage Union",
    ],
    [
        "Green Future",
        "Ecological Union",
        "Clean Earth League",
        "Green Alternative",
        "Living Planet",
    ],
    [
        "Enough Is Enough",
        "The Outsiders",
        "Broom Movement",
        "Voice of the Forgotten",
        "Clean Slate",
    ],
];
