//! Rule, parties, laws and society of a country from its row.
use super::*;
use GroupKind as Who;
use Statute as S;

/// The country of the pack whose offices and institutions are copied.
pub(super) fn template(regime: &Regime) -> &'static str {
    match regime {
        Regime::Parliamentary => "DEU",
        Regime::Presidential => "BRA",
        Regime::SemiPresidential => "FRA",
        Regime::SingleParty => "CUB",
        Regime::AbsoluteMonarchy => "SAU",
        Regime::Theocracy => "IRN",
        Regime::Personalist => "PRK",
        Regime::Military => "MMR",
    }
}
const FEDERAL: &str = "ARE ARG AUS AUT BEL BIH CHE COM ETH MEX MYS NGA SRB VEN";
pub(super) fn territorial_form(land: &Land) -> &'static str {
    if FEDERAL.split(' ').any(|c| c == land.code) {
        "federation"
    } else if land.regime.competitive() && land.wealth >= 2 {
        "decentralized_unitary"
    } else {
        "delegated_unitary"
    }
}
/// The first of two names where a country is led by a pair.
pub(super) fn leader(land: &Land) -> &'static str {
    let all = land.row.leader.as_str();
    all.split(" and ").next().unwrap_or(all)
}
pub(super) fn office(land: &Land) -> &'static str {
    match land.row.leader_office.as_str() {
        "President and head of government" => "President",
        "Co-Chairmen of the Council of Ministers" => "Co-Chairman of the Council of Ministers",
        title => title,
    }
}
/// The name without its abbreviation, and a short key from it.
fn party_name(full: &'static str) -> (&'static str, String) {
    let (name, short) = match full.split_once(" (") {
        Some((name, rest)) => (name, Some(rest.trim_end_matches(')'))),
        None => (full, None),
    };
    let plain = |s: &str| -> String {
        let letters = s.chars().filter(char::is_ascii_alphanumeric);
        letters.collect::<String>().to_lowercase()
    };
    let initials = || -> String {
        let words = name.split([' ', '-']).filter_map(|w| w.chars().next());
        plain(&words.filter(|c| c.is_uppercase()).collect::<String>())
    };
    let key = short.map(plain).filter(|k| (2..=12).contains(&k.len()));
    let key = key.unwrap_or_else(initials);
    (name, if key.len() < 2 { plain(name) } else { key })
}
fn speaks_for(ideology: &str) -> &'static [Who] {
    match ideology {
        "social_democracy" => &[Who::Labour, Who::Professionals, Who::Civic],
        "socialism" | "communism" => &[Who::Labour, Who::Farmers],
        "conservatism" => &[Who::Business, Who::Farmers, Who::CivilService],
        "national_conservatism" => &[Who::Security, Who::Farmers, Who::Faith],
        "christian_democracy" => &[Who::Faith, Who::Business, Who::Farmers],
        "liberalism" => &[Who::Business, Who::Professionals],
        "political_islam" | "monarchism" => &[Who::Faith, Who::CivilService],
        "green" => &[Who::Civic, Who::Professionals],
        "military_nationalism" => &[Who::Security, Who::CivilService],
        "populism" => &[Who::Labour, Who::Farmers],
        "regionalism" => &[Who::Farmers, Who::Civic],
        _ => &[Who::CivilService, Who::Professionals],
    }
}
/// Wishes for income tax, services and welfare around today's level, further the more a
/// party stands to one side.
fn wants(land: &Land, economic: i32) -> [(i32, i32, i32); 3] {
    let tax = (economy::tax(land) - economic / 10).clamp(14, 41);
    let services = (land.by_wealth([5, 6, 8, 10]) - economic / 25).clamp(6, 14);
    let welfare = (land.by_wealth([2, 2, 3, 5]) - economic / 30).clamp(1, 8);
    let care = 2 + economic.abs() / 30;
    [
        (care.min(5), tax - 4, tax + 4),
        (3, services - 2, services + 2),
        (3, (welfare - 1).max(0), welfare + 2),
    ]
}
/// The most parties a country follows; the smallest join "others".
const PARTIES: usize = 6;
pub(super) fn parties(land: &Land) -> (&'static [KitParty], &'static [&'static str]) {
    let mut rows: Vec<&'static PartyRow> = land.row.parties.iter().collect();
    // Without an assembly the parties of the table are those a coup sent home.
    if ruled_without_parties(land) {
        rows.clear();
    }
    let weight = |p: &PartyRow| {
        p.seats
            .unwrap_or(if p.governing { 40.0 } else { 6.0 })
            .max(1.0)
    };
    let ours = |p: &PartyRow| p.leader.as_deref() == Some(leader(land));
    rows.sort_by(|a, b| {
        (ours(b), b.governing)
            .cmp(&(ours(a), a.governing))
            .then(weight(b).total_cmp(&weight(a)))
    });
    rows.truncate(PARTIES);
    if rows.is_empty() {
        return court(land);
    }
    let weights: Vec<i64> = rows.iter().map(|p| (weight(p) * 10.0) as i64).collect();
    // Everybody listed keeps at least one seat in a hundred.
    let shares = split(100 - rows.len() as i32, &weights);
    let mut keys: Vec<String> = vec![];
    let mut list = vec![];
    for (p, share) in rows.iter().zip(shares) {
        let (name, mut key) = party_name(&p.name);
        while keys.contains(&key) {
            key.push('x');
        }
        keys.push(key.clone());
        let id = keep(format!("{}:{key}", land.code));
        let base = if land.regime.competitive() || rows.len() > 1 {
            (share + 1) * 9
        } else {
            700
        };
        list.push(KitParty {
            profile: profile(id, p.economic.clamp(-90, 90), p.social.clamp(-90, 90), base),
            name,
            leader: p.leader.as_deref().unwrap_or("Collective leadership"),
            ideology: &p.ideology,
            seats: share + 1,
            speaks_for: speaks_for(&p.ideology),
            wants: Some(wants(land, p.economic)),
        });
    }
    let governing = rows.iter().take_while(|p| p.governing || ours(p)).count();
    let ids = list.iter().take(governing.max(1)).map(|p| p.profile.party);
    let ids = hold(ids.collect());
    (hold(list), ids)
}
fn ruled_without_parties(land: &Land) -> bool {
    match land.regime {
        Regime::Military => true,
        Regime::AbsoluteMonarchy => !land.row.houses.iter().any(|h| !h.upper),
        Regime::Personalist => land.row.houses.is_empty(),
        _ => false,
    }
}
/// The circle that rules where there are no parties.
fn court(land: &Land) -> (&'static [KitParty], &'static [&'static str]) {
    let (key, name, ideology, society, groups): (_, _, _, _, &'static [Who]) = match land.regime {
        Regime::AbsoluteMonarchy => (
            "court",
            "Royal Court",
            "monarchism",
            70,
            &[Who::Faith, Who::CivilService, Who::Business],
        ),
        Regime::Military if land.code == "SOM" => (
            "factions",
            "Council of the Factions",
            "military_nationalism",
            40,
            &[Who::Security, Who::Business],
        ),
        Regime::Military => (
            "council",
            "Military Council",
            "military_nationalism",
            40,
            &[Who::Security, Who::CivilService],
        ),
        _ => (
            "circle",
            "Presidential Administration",
            "military_nationalism",
            45,
            &[Who::Security, Who::CivilService],
        ),
    };
    let id = keep(format!("{}:{key}", land.code));
    let party = KitParty {
        profile: profile(id, 10, society, 700),
        name,
        leader: leader(land),
        ideology,
        seats: 100,
        speaks_for: groups,
        wants: None,
    };
    (hold(vec![party]), hold(vec![id]))
}
/// Parties of the table that a ruler without an assembly keeps out.
pub(super) fn suspended(land: &Land) -> &'static [(&'static str, (i32, i32))] {
    if !ruled_without_parties(land) {
        return &[];
    }
    let rows = land.row.parties.iter().take(MAX_PARTIES - 1);
    hold(
        rows.map(|p| (party_name(&p.name).0, (p.economic, p.social)))
            .collect(),
    )
}
/// Clout of the eight groups, from the shape of the economy and the kind of rule.
fn power(land: &Land) -> [i32; 8] {
    let farms = (land.stat("farming_permille") / 14) as i32;
    let works = (land.stat("industry_permille") / 25) as i32;
    let armed = (land.stat("military_permille") / 6).min(12) as i32;
    let believers = if land.muslim() { 13 } else { 9 };
    let (soldiers, office, crowd) = match land.regime {
        Regime::Military => (18, 9, 4),
        Regime::Personalist | Regime::SingleParty => (12, 15, 3),
        Regime::AbsoluteMonarchy | Regime::Theocracy => (8, 14, 3),
        _ => (3, 11, 10),
    };
    let raw = [
        14 + 2 * land.wealth as i32,
        8 + works / 2 + land.wealth as i32,
        4 + farms,
        7 + 3 * land.wealth as i32,
        soldiers + armed + land.tension * 2,
        office,
        believers
            + if land.regime == Regime::Theocracy {
                14
            } else {
                0
            },
        crowd,
    ];
    let weights: Vec<i64> = raw.iter().map(|v| i64::from(*v)).collect();
    let shares = split(100, &weights);
    std::array::from_fn(|i| shares[i])
}
fn laws(land: &Land) -> [S; 12] {
    let open = land.regime.competitive();
    let rich = land.wealth == 3;
    let after_soviet = member("cis", land.code);
    let gulf = member("gcc", land.code);
    let left = land.regime == Regime::SingleParty
        || ["LBY", "SYR", "BLR", "TKM", "UZB", "IRQ"].contains(&land.code);
    let oil = economy::oil(land) >= 20;
    [
        match (open, land.row.ballot.as_str()) {
            (true, "proportional") => S::ProportionalBallot,
            (true, _) => S::OpenBallot,
            (false, _) if land.row.houses.is_empty() => S::NoBallot,
            (false, _) => S::ApprovedLists,
        },
        match (open, land.wealth) {
            (true, 3) => S::OpenRecords,
            (true, _) if land.tension < 2 => S::FreePress,
            (true, _) => S::LicensedPress,
            (false, _) if left || land.regime == Regime::Theocracy => S::StatePress,
            _ => S::LicensedPress,
        },
        match (open, land.tension) {
            _ if left => S::SecretPolice,
            (true, 0) if rich => S::CommunityPolicing,
            (true, 0 | 1) => S::NationalPolice,
            (false, 0) if !gulf => S::SecretPolice,
            _ => S::Gendarmerie,
        },
        match (open, land.region) {
            (false, _) if left || land.regime == Regime::Military => S::PoliticalArmy,
            (true, "europe") if land.code != "IRL" && land.code != "LUX" => S::SelectiveService,
            _ if ["ISR", "ERI", "SGP", "TWN", "CHE"].contains(&land.code) => S::NationalService,
            _ if after_soviet => S::NationalService,
            _ => S::VolunteerArmy,
        },
        match land.wealth {
            _ if left => S::CommandEconomy,
            3 if land.region == "europe" => S::SocialMarket,
            3 if !gulf => S::FreeMarket,
            1 | 2 if open && land.region != "eurasia" => S::FreeMarket,
            _ => S::GuidedMarket,
        },
        match land.wealth {
            _ if left => S::SelfReliance,
            3 => S::OpenTrade,
            1 | 2 => S::ManagedTrade,
            _ => S::ProtectedMarkets,
        },
        match land.wealth {
            _ if oil => S::StateLevies,
            3 => S::ProgressiveTax,
            _ if land.code == "EST" || land.code == "LVA" => S::FlatTax,
            _ => S::ConsumptionTax,
        },
        match (open, land.region) {
            _ if gulf => S::UnionsBanned,
            (true, "europe") if ["AUT", "SWE", "DNK", "NLD", "LUX", "NOR"].contains(&land.code) => {
                S::BoardSeats
            }
            (true, _) => S::FreeUnions,
            _ => S::OfficialUnions,
        },
        match land.wealth {
            3 if ["SWE", "DNK", "NOR", "ISL", "NLD"].contains(&land.code) || gulf => {
                S::UniversalCare
            }
            3 if land.region == "europe" => S::SocialInsurance,
            3 => S::WorkTested,
            1 | 2 => S::SocialInsurance,
            _ => S::FamilyCare,
        },
        match land.wealth {
            _ if gulf || land.regime == Regime::Theocracy => S::FaithSchools,
            3 => S::OpenUniversities,
            0 => S::BasicSchools,
            _ => S::NationalSchools,
        },
        match land.wealth {
            _ if gulf => S::GuestWorkers,
            3 if ["AUS", "NZL", "SGP"].contains(&land.code) => S::SkilledEntry,
            _ if left => S::ClosedBorders,
            3 => S::GuestWorkers,
            _ => S::OpenDoor,
        },
        match land.wealth {
            _ if oil => S::ExtractFirst,
            3 => S::CleanAir,
            _ => S::EnergyIndependence,
        },
    ]
}
pub(super) fn modern_laws(land: &Land) -> ModernLaws {
    let open = land.regime.competitive();
    let europe = land.region == "europe";
    let gulf = member("gcc", land.code);
    let soviet = member("cis", land.code) || land.regime == Regime::SingleParty;
    let anchored = [
        "XOF", "XAF", "KMF", "BAM", "BGN", "EEK", "LTL", "ARS", "PAB", "DJF",
    ];
    [
        match (open, land.wealth) {
            (true, 2 | 3) => S::ConstitutionalCourt,
            (true, 1) => S::IndependentCourts,
            (true, _) => S::LimitedReview,
            _ => S::LoyalCourts,
        },
        match land.wealth {
            3 if ["CHE", "AUT", "BEL", "NLD", "LUX", "ISR"].contains(&land.code) => S::HealthFunds,
            3 => S::NationalHealth,
            1 | 2 if europe || soviet => S::NationalHealth,
            2 => S::HealthFunds,
            1 => S::PrivateCover,
            _ => S::OutOfPocket,
        },
        match economy::oil(land) {
            0 if land.wealth == 3 => S::PrivateEnergy,
            0 => S::StateMonopoly,
            _ if land.wealth == 0 => S::Concessions,
            _ => S::NationalChampion,
        },
        match land.wealth {
            _ if anchored.contains(&land.row.currency.as_str()) || gulf => S::FixedAnchor,
            3 => S::IndependentBank,
            _ if open => S::GrowthMandate,
            _ => S::TreasuryBank,
        },
        match (open, land.wealth) {
            (true, 3) if europe => S::DataRights,
            (true, _) => S::WarrantOnly,
            _ => S::BulkCollection,
        },
        match (open, land.wealth) {
            (true, 3) if europe => S::PublicFunding,
            (true, 2 | 3) => S::OpenDonations,
            (false, _) if land.regime == Regime::SingleParty => S::DisciplineInspectors,
            _ => S::QuietFavours,
        },
        match land.wealth {
            _ if soviet && land.code != "ARM" => S::StateLand,
            3 if europe => S::PublicHousing,
            3 => S::LandMarket,
            _ if land.region.contains("america") => S::GreatEstates,
            0 => S::StateLand,
            _ => S::LandMarket,
        },
        match land.wealth {
            _ if gulf || land.code == "AFG" => S::Guardianship,
            3 if europe => S::FamilyLeave,
            3 => S::EqualRights,
            _ if soviet || europe => S::EqualRights,
            _ => S::TraditionalFamily,
        },
        match territorial_form(land) {
            "federation" if open => S::FederalStates,
            "decentralized_unitary" => S::ElectedCouncils,
            _ if open => S::ElectedCouncils,
            _ => S::AppointedGovernors,
        },
        match land.wealth {
            _ if ["CHL", "MEX", "SGP", "KAZ"].contains(&land.code) => S::PensionAccounts,
            0 if !soviet => S::OldAgeAtHome,
            _ => S::StatePension,
        },
    ]
}
/// Leaders so weak at the start that few believe in the state at all.
fn collapsed(land: &Land) -> bool {
    ["SOM", "AFG", "COD", "SLE", "AGO"].contains(&land.code)
}
pub(super) fn opening(land: &Land, parties: &[KitParty], coalition: &[&'static str]) -> Opening {
    // The pillar of an unelected system always sits in government.
    let mut groups: Vec<Who> = pillar(&land.regime).into_iter().collect();
    for p in parties
        .iter()
        .filter(|p| coalition.contains(&p.profile.party))
    {
        for g in p.speaks_for {
            if !groups.contains(g) && groups.len() < 4 {
                groups.push(*g);
            }
        }
    }
    groups.sort_unstable();
    let (given, family) = land.names(1);
    let t = land.tension;
    Opening {
        country: land.code,
        power: power(land),
        coalition: hold(groups),
        laws: laws(land),
        unrest: (8 + 7 * t + if collapsed(land) { 14 } else { 0 }).min(48),
        grievances: (2 + 5 * t + if collapsed(land) { 4 } else { 0 }).min(20),
        loyalty: (68 - 7 * t
            + if land.regime == Regime::Military {
                6
            } else {
                0
            })
        .max(35),
        succession: match land.regime {
            Regime::Personalist | Regime::Military => 38,
            Regime::AbsoluteMonarchy | Regime::Theocracy => 62,
            Regime::SingleParty => 58,
            _ => 66,
        } - 5 * t,
        groups: words::groups(land),
        given,
        family,
    }
}
/// Percent of adults in each walk of life, from the shares of the economy.
pub(super) fn society(land: &Land) -> SocialOpening {
    let s = |key| land.stat(key);
    let farm = s("farming_permille");
    let town = i64::from(land.facts().urban);
    // Farming employs far more people than its share of output.
    let farmers = (farm * 2).min(1000 - town / 2).max(20);
    let w = land.wealth as i64;
    let soldiers = (s("soldiers") * 3000 / land.people.max(1)).clamp(10, 80);
    let weights = [
        90 + s("industry_permille") / 3,
        farmers * 2 / 3,
        40 + 50 * w,
        30 + 33 * w,
        50 + 10 * w,
        55 + 22 * w,
        30 + 6 * w,
        20 + land.facts().ages[13..].iter().sum::<i64>() * 7 / 100,
        soldiers,
        60 + s("unemployed_permille") / 2 + 40 * (3 - w),
    ];
    let shares = split(90, &weights);
    let shares = std::array::from_fn(|i| shares[i] + 1);
    let faith = if land.muslim() {
        66
    } else {
        [62, 50, 38, 22][land.wealth]
    };
    let minorities = (8 + 8 * land.tension).min(35);
    let life = land.facts().life / 10;
    let living = (land.by_wealth([18, 28, 40, 58]) + (life - 65) / 3).clamp(10, 68);
    social(land.code, shares, [faith, minorities], living)
}
/// Broad parts of the electorate: the provinces, and what they lean to.
pub(super) fn vote_regions(land: &Land) -> &'static [VoteRegion] {
    let weights: Vec<i64> = land.provinces.iter().map(|p| i64::from(p.people)).collect();
    let extra = 100 - weights.len() as i32;
    let shares = split(extra, &weights);
    let list = land.provinces.iter().zip(shares).enumerate();
    hold(
        list.map(|(i, (p, share))| {
            let turn = ((land.draw >> (i % 20)) % 5) as i32 - 2;
            let (economy, society) = if p.capital {
                (8, -26)
            } else {
                (turn * 8, 12 + turn * 3)
            };
            part(&p.name, share + 1, economy, society, &[])
        })
        .collect(),
    )
}
/// Year and month of a date in the table; months that are not known become June.
fn date(text: &str) -> Option<(u16, u8, u8)> {
    let mut parts = text.split('-');
    let year: u16 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next().map_or(Some(6), |m| m.parse().ok())?;
    // Votes the table puts in the first weeks of 2000 need days to be held.
    Some((
        year,
        month,
        if (year, month) == (2000, 1) { 24 } else { 15 },
    ))
}
pub(super) fn terms(land: &Land) -> &'static [Term] {
    let id = CountryId(land.code.into());
    let years = land.row.term_years.unwrap_or(5).clamp(2, 6);
    let written = written_article(&id, Article::TermLength, &land.regime)
        .and_then(Provision::term_years)
        .unwrap_or(years);
    // The constitution sets the term of one office; the table knows that of parliament.
    let (head, lower_years) = if term_office(&id, &land.regime) == ElectedOffice::Presidency {
        (written, years)
    } else {
        (years.max(4), written)
    };
    let lower = date(&land.row.next_election).unwrap_or((2002, 6, 15));
    let president = date(&land.row.president_next).unwrap_or(lower);
    let mut list = vec![];
    if !land.regime.competitive() {
        list.push(term(ElectedOffice::Circle, (2002, 3, 15), 5, 100));
    }
    list.push(term(ElectedOffice::Presidency, president, head, 100));
    list.push(term(ElectedOffice::Lower, lower, lower_years, 100));
    if land.row.houses.len() > 1 {
        list.push(term(ElectedOffice::Upper, lower, years, 100));
    }
    if land.regime.competitive() {
        let year = 2001 + (land.draw % 3) as u16;
        list.push(term(ElectedOffice::Regional, (year, 10, 7), 4, 100));
    }
    hold(list)
}
pub(super) fn houses(land: &Land) -> &'static [House] {
    if ruled_without_parties(land) {
        return &[];
    }
    let mut rows: Vec<&'static HouseRow> = land.row.houses.iter().collect();
    rows.sort_by_key(|h| h.upper);
    let id = CountryId(land.code.into());
    let written = written_article(&id, Article::Houses, &land.regime);
    let list = rows.into_iter().filter(|h| h.seats > 0);
    hold(
        list.enumerate()
            .map(|(place, h)| {
                // Of two chambers elected alike, the second one takes the upper place.
                let upper = h.upper || place > 0;
                let (kind, power) = match (upper, land.regime.competitive()) {
                    (true, _) if written == Some(Provision::EqualHouses) => {
                        (ChamberKind::Upper, ChamberPower::Equal)
                    }
                    (true, _) if written == Some(Provision::OneHouse) => {
                        (ChamberKind::Upper, ChamberPower::Advisory)
                    }
                    (false, _) if land.regime == Regime::AbsoluteMonarchy => {
                        (ChamberKind::Lower, ChamberPower::Delay)
                    }
                    (false, _) => (ChamberKind::Lower, ChamberPower::Equal),
                    (true, true) => (ChamberKind::Upper, ChamberPower::Delay),
                    (true, false) => (ChamberKind::Upper, ChamberPower::Advisory),
                };
                house(kind, &h.name, h.seats, power, 0, &[])
            })
            .collect(),
    )
}
pub(super) fn ballot(land: &Land) -> BallotSystem {
    match land.row.ballot.as_str() {
        "fptp" => BallotSystem::FirstPastThePost,
        "two_round" => BallotSystem::TwoRound,
        "mixed" => BallotSystem::Mixed,
        _ => BallotSystem::Proportional,
    }
}
