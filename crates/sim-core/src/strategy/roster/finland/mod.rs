//! Finland on 1 January 2000: Paavo Lipponen's five-party cabinet, a year of the euro, a
//! boom carried by telephones, no alliance, the longest land border with Russia in the
//! European Union and a presidential vote sixteen days away. Sources are in
//! `docs/playable-countries.md`; numbers that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "FIN",
    home: "europe",
    template: "FRA",
    facts: PowerFacts {
        name: "Finland",
        capital: "Helsinki",
        regime: "semi_presidential",
        executive: "Paavo Lipponen",
        office: "Prime Minister",
        currency: "EUR",
        population: 5_176_209,
        gdp: 125_967,
        gdp_published: "125967821110.59",
        tax: 32, services: 10, welfare: 5,
        energy: 86, food: 102, capacity: 96, approval: 54,
        at: [25, 60],
        territorial_form: "decentralized_unitary",
    },
    parties: &[
        KitParty {
            profile: profile("FIN:sdp", -25, -20, 229),
            name: "Social Democratic Party", leader: "Paavo Lipponen",
            ideology: "social_democracy", seats: 26,
            speaks_for: &[Who::Labour, Who::CivilService],
            wants: Some([(3, 28, 38), (4, 9, 14), (3, 4, 8)]),
        },
        KitParty {
            profile: profile("FIN:kesk", 5, 25, 224),
            name: "Centre Party", leader: "Esko Aho",
            ideology: "centrism", seats: 24,
            speaks_for: &[Who::Farmers, Who::Faith],
            wants: Some([(3, 24, 33), (3, 8, 12), (3, 4, 7)]),
        },
        KitParty {
            profile: profile("FIN:kok", 35, 10, 210),
            name: "National Coalition Party", leader: "Sauli Niinistö",
            ideology: "conservatism", seats: 23,
            speaks_for: &[Who::Business, Who::Professionals],
            wants: Some([(4, 20, 29), (3, 6, 11), (2, 2, 5)]),
        },
        KitParty {
            profile: profile("FIN:vas", -50, -25, 109),
            name: "Left Alliance", leader: "Suvi-Anne Siimes",
            ideology: "democratic_socialism", seats: 10,
            speaks_for: &[Who::Labour],
            wants: Some([(3, 30, 42), (4, 10, 15), (4, 5, 9)]),
        },
        KitParty {
            profile: profile("FIN:vihr", -15, -50, 73),
            name: "Green League", leader: "Satu Hassi",
            ideology: "green", seats: 6,
            speaks_for: &[Who::Civic, Who::Professionals],
            wants: Some([(2, 26, 36), (3, 9, 13), (3, 4, 8)]),
        },
        KitParty {
            profile: profile("FIN:sfp", 20, -20, 51),
            name: "Swedish People's Party", leader: "Jan-Erik Enestam",
            ideology: "liberalism", seats: 6,
            speaks_for: &[Who::Professionals, Who::Business],
            wants: Some([(3, 22, 31), (3, 8, 12), (2, 3, 6)]),
        },
        KitParty {
            profile: profile("FIN:skl", 0, 50, 42),
            name: "Christian League", leader: "Bjarne Kallis",
            ideology: "conservatism", seats: 5,
            speaks_for: &[Who::Faith],
            wants: Some([(2, 24, 33), (3, 8, 12), (3, 4, 7)]),
        },
    ],
    suspended: &[],
    coalition: &["FIN:sdp", "FIN:kok", "FIN:vas", "FIN:vihr", "FIN:sfp"],
    profile: KitNation {
        color: [166, 198, 222],
        army: 17, navy: 5, air: 13, envoys: 3, prestige: 42, assertiveness: 6,
        neighbours: &["RUS"],
        trait_name: "The Quiet Mediator",
        trait_text: "A tradition of neutrality makes Finland an accepted host for talks between rivals.",
        trait_effects: &[(E::EnvoyEffect, 12), (E::Research, 5)],
    },
    relations: &[
        ("BRA", 20, &[]), ("CHN", 18, &[]), ("CUB", 6, &[]),
        ("DEU", 54, &[Pact::Trade]), ("FRA", 42, &[Pact::Trade]), ("GBR", 44, &[Pact::Trade]),
        ("IND", 20, &[]), ("IRN", 4, &[]), ("JPN", 30, &[]),
        ("MMR", -14, &[]), ("PRK", -12, &[]), ("RUS", 22, &[]), ("SAU", 6, &[]),
        ("USA", 42, &[]), ("ZAF", 32, &[]),
        ("ITA", 38, &[Pact::Trade]), ("TUR", 10, &[]), ("PAK", 4, &[]),
        ("POL", 28, &[]), ("UKR", 18, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "The Connected Country", icon: "device_mobile",
            text: "Bring fast data networks and digital services to every part of a thinly populated country.",
            effects: &[(E::Research, 4, None), (E::Income, 10, None)],
        },
        KitAgenda {
            name: "Credible National Defence", icon: "shield",
            text: "Keep a large trained reserve, since no ally is bound to come to Finland's aid.",
            effects: &[(E::Army, 8, None), (E::Readiness, 6, None)],
        },
        KitAgenda {
            name: "The Northern Dimension", icon: "compass",
            text: "Draw the European Union's attention and money to the Baltic and Arctic north.",
            effects: &[(E::RegionInfluence, 6, Some("europe")), (E::Prestige, 4, None)],
        },
    ],
    leanings: &[
        ("EST", 32), ("SWE", 14), ("NOR", 8), ("DNK", 6), ("ISL", 6), ("LVA", 12), ("LTU", 8),
    ],

    politics: Opening {
        country: "FIN",
        power: [18, 23, 8, 17, 6, 14, 4, 10],
        coalition: &[Who::Business, Who::Labour, Who::Professionals],
        laws: [
            S::ProportionalBallot, S::FreePress, S::NationalPolice, S::NationalService, S::SocialMarket,
            S::OpenTrade, S::ProgressiveTax, S::FreeUnions, S::UniversalCare,
            S::OpenUniversities, S::SkilledEntry, S::CleanAir,
        ],
        unrest: 5, grievances: 2, loyalty: 64, succession: 82,
        groups: [
            "Paper, Metal and Telephone Works", "Central Union Hall", "Dairy and Forest Owners", "Teachers and Engineers",
            "Reserve Officers' Circle", "The Ministries by the Harbour", "Parish Councils", "Associations for Everything",
        ],
        given: ["Tapio", "Marjatta", "Veikko", "Irmeli", "Jorma", "Sirkka", "Olavi", "Birgit"],
        family: ["Kuusivaara", "Lehtoranta", "Haapasuo", "Ruskovuo", "Nyholmén", "Pihlajisto", "Suvanne", "Tervamäki"],
    },
    modern_laws: [
        S::IndependentCourts, S::NationalHealth, S::NationalChampion, S::IndependentBank,
        S::DataRights, S::PublicFunding, S::LandMarket, S::FamilyLeave, S::ElectedCouncils,
        S::StatePension,
    ],
    society: social("FIN", [20, 5, 17, 16, 6, 15, 6, 9, 1, 5], [12, 7], 62),
    names: Names {
        country: "FIN",
        given: ["Aila", "Reijo", "Kaisu", "Teuvo", "Ritva", "Eero", "Solveig", "Pentti", "Outi", "Lauri"],
        family: ["Honkavaara", "Kivelämaa", "Lampisalo", "Myrskylä", "Ojansuu", "Rautakorpi", "Sjöstrand", "Talvitie", "Vainionpää", "Ylitörmä"],
    },
    regions: &[
        part("Helsinki and Uusimaa", 27, 15, -35, &[("FIN:kok", 20), ("FIN:vihr", 60), ("FIN:kesk", -70), ("FIN:sfp", 25)]),
        part("The Southwest and Åland", 14, 5, 0, &[("FIN:kok", 10), ("FIN:sfp", 10)]),
        part("The Factory Towns", 22, -20, 0, &[("FIN:sdp", 25), ("FIN:vas", 20), ("FIN:sfp", -90)]),
        part("Ostrobothnia", 9, 10, 40, &[("FIN:kesk", 40), ("FIN:sfp", 180), ("FIN:skl", 40), ("FIN:vihr", -60)]),
        part("Savonia, Karelia and the Lakes", 16, -5, 20, &[("FIN:kesk", 35), ("FIN:skl", 25), ("FIN:sfp", -95)]),
        part("Oulu and Lapland", 12, -10, 15, &[("FIN:kesk", 70), ("FIN:vas", 60), ("FIN:kok", -35), ("FIN:sfp", -95)]),
    ],
    terms: &[
        term(ElectedOffice::Presidency, (2000, 1, 16), 6, 100),
        term(ElectedOffice::Regional, (2000, 10, 22), 4, 100),
        term(ElectedOffice::Lower, (2003, 3, 16), 4, 100),
    ],
    houses: &[
        house(ChamberKind::Lower, "Eduskunta", 200, ChamberPower::Equal, 3, &[
            ("FIN:sdp", 51), ("FIN:kesk", 48), ("FIN:kok", 46), ("FIN:vas", 20),
            ("FIN:vihr", 11), ("FIN:sfp", 11), ("FIN:skl", 10),
        ]),
    ],
    ballot: BallotSystem::Proportional,
    threshold: 0,
    turnout: 65,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "FIN", crews: 2, openness: 100, growth: 20, science: 72,
        levels: [0, 0, 0, 1, 4, 9, 9, 14, 3, 17, 2, 19, 6, 1], deposits: [0, 0, 0, 3],
        needs: [170, 70, 40, 30, 120, 110, 80, 240, 270, 270, 105, 470, 320, 40],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "combined_cycle",
            "modern_pharmacology", "guided_weapons", "trunk_routes", "high_yield_seeds", "mass_schooling",
            "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence", "open_universities"],
        taste: &[Electronics, Machinery, Services, Consumer],
    },
    character: character_of("FIN", &[TechBranch::Computing, TechBranch::Society, TechBranch::Industry],
        &[ResearchFocus::Universities, ResearchFocus::StartupTowns],
        &["mobile_computing", "broadband_networks", "open_networks", "circular_materials"],
        &["science_city", "supercomputer", "rail_network"]),
    habits: ResearchHabits { carriers: false, fast_trains: false, engineered_crops: false, new_reactors: true },
    credit: credit_of("FIN", 44, CreditSource::GeneralGovernment, 50, 10, 275, 86, 300, BankMandate::Independent),
    currency: currency_of("FIN", CurrencyRegime::Union, CurrencySource::Commission, false, 642, CurrencySource::WorldBank),
    former_need: 7,
    sells_energy: false,

    forces: KitForces {
        officers: Officers {
            given: ["Aarne", "Heikki", "Ilkka", "Jaana", "Kalevi", "Merja", "Risto", "Tuula"],
            family: ["Aarnikoski", "Hietasalo", "Isotalus", "Jokiranta", "Karhumaa", "Korpisaari", "Leppävuori",
                "Mustalahti", "Palojärvi", "Rantakangas", "Salmenkari", "Tuomikoski"],
            family_first: false,
        },
        army: &[(FormationKind::Infantry, 80), (FormationKind::Special, 20)],
        navy: &[(FormationKind::Escort, 100)],
        air: &[(FormationKind::Fighter, 100)],
        doctrine: Some(Doctrine::Depth), steps: 2,
        borders: &["SWE", "NOR"],
        fronts: &[("RUS", Terrain::Plains, "The lakes and forest front")],
        winter: true,
    },
    nuclear: KitNuclear { force: None, civil: 24, treaty: true, test_ban: AccordStage::Member, sheltered: false },

    interests: &[
        interest("FIN", InterestKind::SecurityZone, 3, "The southern shore", "Estonia lies eighty kilometres away and shares close language and trade ties.", &["EST"]),
        interest("FIN", InterestKind::Partner, 3, "The Nordic neighbours", "Open borders, shared institutions and close cooperation in the Nordic Council.", &["SWE", "NOR", "DNK", "ISL"]),
        interest("FIN", InterestKind::Partner, 2, "The core of the union", "A small member gains most when the large members keep to common rules.", &["DEU", "FRA"]),
        interest("FIN", InterestKind::Lifeline, 2, "The eastern border", "Fuel, timber and freight cross a long border that both sides want to keep calm.", &["RUS"]),
        interest("FIN", InterestKind::Ambition, 2, "Baltic enlargement", "Three neighbours want to join the European Union, and Finland supports them.", &["EST", "LVA", "LTU"]),
    ],
    stakes: &[
        (FlashpointId::Balkans, stake_of("FIN", None, 1)),
        (FlashpointId::Levant, stake_of("FIN", None, 1)),
    ],
    ties: &[],
    envoys: (["Annukka", "Göran", "Helvi", "Jussi", "Leena", "Torsten"],
        ["Aaltovirta", "Björkenholm", "Hovilainen", "Kaskela", "Lindroosila", "Vuorenmaa"], false),
    infamy: 0,
    city: "Helsinki",

    provinces: &[
        province("uusimaa", "Helsinki and Uusimaa", 268, 369, 86, 0, true, [249, 603], &[Services, Electronics, Chemicals],
            &["FIN-3193"]),
        province("southwest", "Finland Proper", 86, 85, 78, 0, true, [225, 606], &[Machinery, Electronics, Pharma, Grain],
            &["FIN-3191"]),
        province("aland", "Åland", 5, 6, 72, 0, true, [199, 601], &[Services],
            &["ALD-4810", "ALD-4812", "ALD-4814", "ALD-4817", "ALD-4818", "ALD-4819", "ALD-4820", "ALD-4821", "ALD-4822", "ALD-4823", "ALD-4824"]),
        province("satakunta", "Satakunta", 45, 40, 72, 0, true, [220, 615], &[Metals, Machinery],
            &["FIN-3192"]),
        province("pirkanmaa", "Tampere and Pirkanmaa", 87, 83, 78, 0, false, [238, 616], &[Machinery, Electronics, Consumer],
            &["FIN-3186"]),
        province("hame", "Tavastia and Lahti", 72, 56, 76, 0, false, [252, 611], &[Steel, Consumer, Grain],
            &["FIN-3185", "FIN-3184"]),
        province("southeast", "Kymi and South Karelia", 61, 62, 74, 0, true, [275, 610], &[Consumer, Chemicals],
            &["FIN-3187", "FIN-3188"]),
        province("savonia", "Savonia", 81, 58, 66, 1, false, [275, 627], &[Consumer, Machinery],
            &["FIN-3189", "FIN-3178"]),
        province("north_karelia", "North Karelia", 34, 25, 60, 2, false, [298, 628], &[Consumer, Metals],
            &["FIN-3190"]),
        province("central", "Central Finland", 51, 43, 70, 0, false, [256, 625], &[Machinery, Consumer],
            &["FIN-3177"]),
        province("ostrobothnia", "Ostrobothnia", 85, 66, 70, 0, true, [228, 630], &[Machinery, Grain, Metals],
            &["FIN-3183", "FIN-3182", "FIN-3181"]),
        province("oulu", "Oulu and Kainuu", 88, 76, 66, 1, true, [267, 648], &[Electronics, Steel, Consumer],
            &["FIN-3180", "FIN-3179"]),
        province("lapland", "Lapland", 37, 31, 56, 2, true, [264, 675], &[Steel, Metals, Services],
            &["FIN-3176"]),
    ],
    brief: PowerBrief {
        challenge: 1,
        appeal: "Five million people, a leading telephone maker, a budget surplus and a long, calm eastern border.",
        problems: [
            "Growth depends on a single company",
            "One worker in ten has no job",
            "No ally is bound to help in a war",
        ],
        plan: [
            "Win the presidency on 16 January",
            "Settle who leads under the new constitution of 1 March",
            "Save the surplus and train beyond telephones",
        ],
    },
};
