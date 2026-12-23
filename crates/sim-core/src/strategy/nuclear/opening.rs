//! The world of 1 January 2000. `NUCLEAR_RECORD` holds what was publicly known or widely
//! reported at the time; the tables below it are authored game values that follow the
//! same order of size without claiming any figure.
use super::*;

simple_enum!(
    /// How firmly the public record supports a statement.
    RecordBasis { Known => "Public fact", Reported => "Widely reported, not confirmed", Authored => "Game value" }
);
/// One statement about a country, by code.
pub struct NuclearRecord {
    pub code: &'static str,
    pub basis: RecordBasis,
    pub text: &'static str,
}
const fn known(code: &'static str, text: &'static str) -> NuclearRecord {
    NuclearRecord {
        code,
        basis: RecordBasis::Known,
        text,
    }
}
const fn reported(code: &'static str, text: &'static str) -> NuclearRecord {
    NuclearRecord {
        code,
        basis: RecordBasis::Reported,
        text,
    }
}
pub const NUCLEAR_RECORD: &[NuclearRecord] = &[
    known(
        "USA",
        "A declared nuclear power with one of the two largest arsenals. Signed the test ban in 1996; its Senate voted against ratifying it in October 1999.",
    ),
    known(
        "RUS",
        "A declared nuclear power with one of the two largest arsenals. Bound with the United States by a treaty limiting long-range weapons and another limiting missile defence.",
    ),
    known(
        "GBR",
        "A declared nuclear power. Since 1998 its weapons are carried by submarines alone.",
    ),
    known(
        "FRA",
        "A declared nuclear power. It closed its land-based missiles in the 1990s and keeps submarines and aircraft.",
    ),
    known(
        "CHN",
        "A declared nuclear power that has promised never to use its weapons first.",
    ),
    known(
        "IND",
        "Tested weapons in May 1998. Never joined the non-proliferation treaty.",
    ),
    known(
        "PAK",
        "Tested weapons in May 1998, weeks after India. Never joined the non-proliferation treaty.",
    ),
    reported(
        "ISR",
        "Widely believed to hold nuclear weapons. Its governments neither confirm nor deny it. Outside the non-proliferation treaty.",
    ),
    known(
        "PRK",
        "Had tested nothing. An agreement of 1994 with the United States froze its reactor programme, and inspectors could not account for all its past work.",
    ),
    known(
        "IRN",
        "A member of the non-proliferation treaty, building a civil power station with Russian help. The United States accused it of wanting weapons; its government denied it.",
    ),
    known(
        "ZAF",
        "Announced in 1993 that it had built a small number of weapons and taken them all apart. Joined the non-proliferation treaty in 1991.",
    ),
    known(
        "BRA",
        "Ended a military research programme around 1990 and joined the non-proliferation treaty in 1998.",
    ),
    known(
        "JPN",
        "A large civil nuclear industry, no weapons, and a stated policy of never having them. Protected by its alliance with the United States.",
    ),
    known(
        "DEU",
        "A large civil nuclear industry and no weapons of its own, a promise written into the treaty on reunification.",
    ),
    reported(
        "DEU",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "GBR",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "ITA",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "TUR",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "NLD",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "BEL",
        "American weapons were stationed on its soil under the alliance.",
    ),
    known(
        "UKR",
        "Gave up the weapons left on its soil by the Soviet Union; the last were gone by 1996.",
    ),
    known(
        "KAZ",
        "Gave up the weapons left on its soil by the Soviet Union in the 1990s.",
    ),
    known(
        "BLR",
        "Gave up the weapons left on its soil by the Soviet Union in the 1990s.",
    ),
    known(
        "IRQ",
        "Inspectors took apart its weapons programme after the war of 1991. None had been in the country since December 1998.",
    ),
    known("CUB", "Had not joined the non-proliferation treaty."),
    known(
        "SAU",
        "A member of the non-proliferation treaty that had not signed the test ban.",
    ),
    known(
        "MMR",
        "A member of the non-proliferation treaty that had signed the test ban.",
    ),
];
/// What the public record says about a country.
pub fn nuclear_record(code: &str) -> impl Iterator<Item = &'static NuclearRecord> + '_ {
    NUCLEAR_RECORD.iter().filter(move |r| r.code == code)
}

/// Authored strength of land missiles, submarines and bombers, then early warning.
const FORCES: [(&str, [i32; 3], i32); 6] = [
    ("USA", [28, 44, 28], 92),
    ("RUS", [52, 26, 16], 66),
    ("FRA", [0, 14, 5], 55),
    ("GBR", [0, 13, 0], 60),
    ("CHN", [13, 1, 4], 25),
    ("IND", [2, 0, 4], 12),
];
/// Authored size of civil nuclear industry.
const CIVIL: [(&str, i32); 15] = [
    ("USA", 95),
    ("RUS", 85),
    ("FRA", 95),
    ("GBR", 80),
    ("CHN", 45),
    ("IND", 50),
    ("JPN", 92),
    ("DEU", 85),
    ("BRA", 45),
    ("ZAF", 55),
    ("IRN", 24),
    ("PRK", 30),
    ("SAU", 4),
    ("CUB", 6),
    ("MMR", 2),
];
pub(in crate::strategy) fn nuclear_civil(code: &str) -> Option<i32> {
    let known = CIVIL.iter().find(|x| x.0 == code).map(|x| x.1);
    known.or_else(|| power_kit(code).map(|k| k.nuclear.civil))
}
const OUTSIDE_NPT: [&str; 2] = ["IND", "CUB"];
/// Ratified the test ban before 1 January 2000.
const TEST_BAN_MEMBERS: [&str; 6] = ["GBR", "FRA", "DEU", "JPN", "BRA", "ZAF"];
const TEST_BAN_SIGNED: [&str; 5] = ["USA", "RUS", "CHN", "IRN", "MMR"];
const SMALLER: [(&str, i32, bool); 2] = [("PAK", 5, true), ("ISR", 9, false)];

impl NuclearState {
    pub fn opening(content: &Content) -> Self {
        let (Some(rules), Ok(start)) = (&content.strategy, content.start_day()) else {
            return Self::default();
        };
        let has = |id: &CountryId| rules.nation(id).is_some();
        let c = |code: &str| CountryId(code.into());
        let nations: BTreeMap<CountryId, NuclearNation> = rules
            .nations
            .iter()
            .map(|p| {
                let id = &p.country;
                let code = id.0.as_str();
                let mut n = NuclearNation::blank(start);
                let kit = power_kit(code).map(|k| &k.nuclear);
                let force = FORCES
                    .iter()
                    .find(|f| f.0 == code)
                    .map(|f| (f.1, f.2))
                    .or_else(|| kit.and_then(|k| k.force));
                if let Some((legs, warning)) = force {
                    n.warning = warning;
                    n.tested = true;
                    for (l, strength) in n.legs.iter_mut().zip(legs) {
                        if strength > 0 {
                            *l = NuclearForce {
                                strength: strength,
                                quality: 60 + warning / 5,
                                readiness: 45,
                                baseline: strength,
                            };
                        }
                    }
                } else if p.nuclear {
                    n.legs[2] = NuclearForce {
                        strength: 3,
                        quality: 50,
                        readiness: 45,
                        baseline: 3,
                    };
                }
                n.civil = nuclear_civil(code).unwrap_or(5);
                let regime = content
                    .country(id)
                    .map_or(Regime::Parliamentary, |d| d.regime.clone());
                n.authority = natural_authority(&regime);
                match code {
                    "USA" => {
                        n.policy.purpose = NuclearPurpose::Allies;
                        n.policy.umbrella = ["DEU", "GBR", "JPN"]
                            .into_iter()
                            .chain(sheltered_powers())
                            .map(c)
                            .filter(has)
                            .collect();
                        n.policy.hosts = ["BEL", "DEU", "GBR", "ITA", "NLD", "TUR"]
                            .into_iter()
                            .filter(|h| has(&c(h)) || rules.minor(h).is_some())
                            .map(String::from)
                            .collect();
                        n.policy.openness = NuclearOpenness::Open;
                        n.policy.exports = NuclearExports::Strict;
                        n.aim = NuclearAim::Warfighting;
                        n.shield = 4;
                    }
                    "RUS" => {
                        n.aim = NuclearAim::Warfighting;
                        n.declared = NuclearDoctrine::FirstUse;
                        n.doctrine = NuclearDoctrine::FirstUse;
                        n.authority = LaunchAuthority::LeaderAndMinister;
                        n.shield = 4;
                    }
                    "GBR" | "FRA" => n.policy.openness = NuclearOpenness::Open,
                    "CHN" => {
                        n.declared = NuclearDoctrine::NoFirstUse;
                        n.doctrine = NuclearDoctrine::NoFirstUse;
                        n.policy.openness = NuclearOpenness::Secret;
                    }
                    "IND" => {
                        n.declared = NuclearDoctrine::NoFirstUse;
                        n.doctrine = NuclearDoctrine::NoFirstUse;
                    }
                    "ZAF" | "BRA" => n.renounced = true,
                    "PRK" => {
                        n.policy.inspectors = false;
                        n.policy.openness = NuclearOpenness::Secret;
                        n.programme = Some(NuclearProgramme {
                            stage: ProgrammeStage::BuildUp,
                            progress: 60,
                            effort: ProgrammeEffort::Slow,
                            open: false,
                            cover: true,
                            frozen: true,
                            help: None,
                            started: start,
                            // The programme's past was public; its present was the question.
                            known: rules
                                .nations
                                .iter()
                                .filter(|x| &x.country != id)
                                .map(|x| (x.country.clone(), 45))
                                .collect(),
                            exposed: false,
                        });
                    }
                    _ => {}
                }
                if !OUTSIDE_NPT.contains(&code) && kit.is_none_or(|k| k.treaty) {
                    n.accords.insert(
                        NuclearAccord::NonProliferation,
                        AccordStanding::since(AccordStage::Member, start),
                    );
                } else {
                    n.policy.inspectors = false;
                }
                let ban = if let Some(k) = kit {
                    k.test_ban
                } else if TEST_BAN_MEMBERS.contains(&code) {
                    AccordStage::Member
                } else if TEST_BAN_SIGNED.contains(&code) {
                    AccordStage::Signed
                } else {
                    AccordStage::Outside
                };
                n.accords
                    .insert(NuclearAccord::TestBan, AccordStanding::since(ban, start));
                (id.clone(), n)
            })
            .collect();
        // Direct lines that had been announced by the end of the 1990s.
        let mut hotlines: Vec<(CountryId, CountryId)> = [
            ("RUS", "USA"),
            ("GBR", "RUS"),
            ("FRA", "RUS"),
            ("CHN", "USA"),
            ("CHN", "RUS"),
        ]
        .into_iter()
        .map(|(a, b)| (c(a), c(b)))
        .filter(|(a, b)| has(a) && has(b))
        .collect();
        hotlines.sort();
        Self {
            nations,
            smaller: SMALLER
                .into_iter()
                .filter(|x| rules.minor(x.0).is_some())
                .map(|(code, strength, declared)| {
                    (code.into(), SmallerArsenal { strength, declared })
                })
                .collect(),
            hotlines,
            ..Default::default()
        }
    }
    /// The arms-limitation treaties between the two largest arsenals, as one text.
    pub(in crate::strategy) fn opening_treaty(
        &self,
        id: u64,
        start: CampaignDay,
    ) -> Option<Treaty> {
        let (rus, usa) = (CountryId("RUS".into()), CountryId("USA".into()));
        let gives = |c: &CountryId| -> Option<Vec<TreatyArticle>> {
            let n = self.nations.get(c).filter(|n| n.armed())?;
            Some(
                [
                    NuclearArticle::Limit {
                        cap: round_to_five(n.total()),
                    },
                    NuclearArticle::ShieldLimit,
                    NuclearArticle::Inspections,
                ]
                .into_iter()
                .map(TreatyArticle::Nuclear)
                .collect(),
            )
        };
        Some(Treaty {
            id,
            a_gives: gives(&rus)?,
            b_gives: gives(&usa)?,
            a: rus,
            b: usa,
            signed: start,
            expires: CampaignDay::new(start.units() + 3650),
            years: 10,
            imposed: false,
        })
    }
}
