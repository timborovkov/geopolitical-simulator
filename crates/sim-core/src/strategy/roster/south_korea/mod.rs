//! South Korea on 1 January 2000: a president in the second of his five years, a cabinet
//! shared with a smaller party that is about to leave it, an economy two years after its
//! crash, and an armistice line forty kilometres north of the capital. The president's
//! party still carries its first name; it took another on 20 January 2000. Sources are in
//! `docs/playable-countries.md`; numbers that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "KOR",
    home: "east_asia",
    template: "BRA",
    facts: PowerFacts {
        name: "South Korea",
        capital: "Seoul",
        regime: "presidential",
        executive: "Kim Dae-jung",
        office: "President",
        currency: "KRW",
        population: 47_008_111,
        gdp: 576_179,
        gdp_published: "576179387819.613",
        tax: 22, services: 8, welfare: 2,
        energy: 72, food: 78, capacity: 80, approval: 50,
        at: [128, 36],
        territorial_form: "delegated_unitary",
    },
    parties: &[
        KitParty {
            profile: profile("KOR:ncnp", -10, -20, 325),
            name: "National Congress for New Politics", leader: "Kim Dae-jung",
            ideology: "liberalism", seats: 35,
            speaks_for: &[Who::Professionals, Who::Farmers],
            wants: Some([(3, 18, 28), (3, 6, 11), (4, 2, 5)]),
        },
        KitParty {
            profile: profile("KOR:gnp", 35, 30, 365),
            name: "Grand National Party", leader: "Lee Hoi-chang",
            ideology: "conservatism", seats: 46,
            speaks_for: &[Who::Business, Who::Security],
            wants: Some([(4, 14, 24), (2, 6, 10), (2, 1, 4)]),
        },
        KitParty {
            profile: profile("KOR:uld", 20, 50, 130),
            name: "United Liberal Democrats", leader: "Kim Jong-pil",
            ideology: "national_conservatism", seats: 19,
            speaks_for: &[Who::CivilService, Who::Security],
            wants: Some([(2, 16, 26), (3, 6, 11), (2, 1, 4)]),
        },
    ],
    suspended: &[],
    coalition: &["KOR:ncnp", "KOR:uld"],
    profile: KitNation {
        color: [88, 172, 176],
        army: 60, navy: 20, air: 30, envoys: 4, prestige: 40, assertiveness: 14,
        neighbours: &["PRK"],
        trait_name: "Rapid Development",
        trait_text: "Factories and officials work fast and deliver large orders ahead of schedule.",
        trait_effects: &[(E::Production, 2), (E::Procurement, 8)],
    },
    relations: &[
        ("BRA", 14, &[]), ("CHN", 18, &[]), ("CUB", -6, &[]),
        ("DEU", 34, &[]), ("FRA", 26, &[]), ("GBR", 34, &[]),
        ("IND", 16, &[]), ("IRN", 4, &[]), ("JPN", 22, &[Pact::Trade]),
        ("MMR", 4, &[]), ("PRK", -48, &[]), ("RUS", 12, &[]), ("SAU", 24, &[]),
        ("USA", 60, &[Pact::Alliance, Pact::Trade]), ("ZAF", 12, &[]),
        ("ITA", 22, &[]), ("TUR", 32, &[]), ("PAK", 8, &[]),
        ("POL", 18, &[]), ("UKR", 12, &[]), ("FIN", 20, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "Reform the Conglomerates", icon: "scales",
            text: "Make the great family-owned groups focus on their main business and reduce their debts.",
            effects: &[(E::Income, 12, None), (E::Administration, 3, None)],
        },
        KitAgenda {
            name: "The Sunshine Policy", icon: "handshake",
            text: "Reduce tension with the North through aid, trade and patient talks.",
            effects: &[(E::Opinion, 16, Some("PRK")), (E::Prestige, 5, None)],
        },
        KitAgenda {
            name: "Broadband for Every Home", icon: "wifi_high",
            text: "Use dense housing to connect most families to fast internet at low cost.",
            effects: &[(E::Research, 2, None), (E::Production, 2, None)],
        },
    ],
    leanings: &[
        ("VNM", 10), ("IDN", 10), ("MNG", 12), ("PHL", 8), ("UZB", 12), ("KAZ", 6), ("THA", 6),
        ("BGD", 6), ("KHM", 6), ("TWN", 4),
    ],

    politics: Opening {
        country: "KOR",
        power: [26, 13, 7, 14, 15, 14, 5, 6],
        coalition: &[Who::Labour, Who::Professionals, Who::CivilService],
        laws: [
            S::OpenBallot, S::FreePress, S::NationalPolice, S::NationalService, S::GuidedMarket,
            S::ManagedTrade, S::ConsumptionTax, S::FreeUnions, S::SocialInsurance,
            S::NationalSchools, S::GuestWorkers, S::EnergyIndependence,
        ],
        unrest: 14, grievances: 5, loyalty: 55, succession: 60,
        groups: [
            "Industrial Conglomerates", "Shipyard and Car Unions", "Rice Farmers' League", "Lawyers and Professors",
            "Armed Forces Command", "Senior Civil Servants", "Churches and Temples", "Citizens' Watch",
        ],
        given: ["Hye-ran", "Tae-gyu", "Soon-ok", "Byung-hoon", "Mi-sook", "Dong-wook", "Kyung-ae", "Chang-ho"],
        family: ["Gwak", "Seok", "Byun", "Namgung", "Do", "Heo", "Ban", "Pyo"],
    },
    modern_laws: [
        S::ConstitutionalCourt, S::HealthFunds, S::NationalChampion, S::IndependentBank, S::WarrantOnly,
        S::OpenDonations, S::LandMarket, S::TraditionalFamily, S::ElectedCouncils, S::StatePension,
    ],
    society: social("KOR", [25, 11, 19, 13, 9, 8, 6, 4, 2, 3], [40, 2], 60),
    names: Names {
        country: "KOR",
        given: ["Ji-hyun", "Seung-woo", "Eun-kyung", "Joon-ho", "Yoo-jin", "Sang-min", "Hee-sun", "Kwang-soo", "Bo-ra", "Woo-sik"],
        family: ["Ahn", "Bae", "Cheon", "Eom", "Gil", "Hwangbo", "Jegal", "Moon", "Seo", "Yeo"],
    },
    regions: &[
        part("Seoul", 22, 5, -15, &[("KOR:ncnp", 10), ("KOR:uld", -45)]),
        part("Incheon and Gyeonggi", 25, 5, -5, &[("KOR:uld", -20)]),
        part("Gangwon", 4, 0, 20, &[("KOR:gnp", 25), ("KOR:ncnp", -20)]),
        part("Chungcheong", 10, 0, 15, &[("KOR:uld", 170), ("KOR:gnp", -35), ("KOR:ncnp", -25)]),
        part("Jeolla and Jeju", 12, -10, -10, &[("KOR:ncnp", 150), ("KOR:gnp", -85), ("KOR:uld", -60)]),
        part("Daegu and North Gyeongsang", 11, 10, 20, &[("KOR:gnp", 55), ("KOR:ncnp", -70), ("KOR:uld", 10)]),
        part("Busan, Ulsan and South Gyeongsang", 16, 5, 5, &[("KOR:gnp", 60), ("KOR:ncnp", -60), ("KOR:uld", -40)]),
    ],
    terms: &[
        term(ElectedOffice::Lower, (2000, 4, 13), 4, 100),
        term(ElectedOffice::Regional, (2002, 6, 13), 4, 100),
        term(ElectedOffice::Presidency, (2002, 12, 19), 5, 100),
    ],
    houses: &[house(ChamberKind::Lower, "National Assembly", 299, ChamberPower::Equal, 7, &[])],
    ballot: BallotSystem::Mixed,
    threshold: 50,
    turnout: 64,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "KOR", crews: 3, openness: 98, growth: 30, science: 52,
        levels: [0, 0, 0, 1, 7, 13, 16, 10, 16, 18, 3, 15, 4, 4], deposits: [0, 0, 2, 1],
        needs: [230, 45, 60, 45, 180, 170, 200, 250, 240, 260, 90, 480, 190, 110],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "combined_cycle",
            "modern_pharmacology", "guided_weapons", "trunk_routes", "container_logistics", "high_yield_seeds",
            "mass_schooling", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Electronics, Vehicles, Steel, Consumer],
    },
    character: character_of("KOR", &[TechBranch::Computing, TechBranch::Industry, TechBranch::Transport],
        &[ResearchFocus::StateChampions, ResearchFocus::BorrowAndImprove],
        &["broadband_networks", "mobile_computing", "grid_batteries"],
        &["rail_network", "great_port", "supercomputer"]),
    habits: ResearchHabits { carriers: false, fast_trains: true, engineered_crops: false, new_reactors: true },
    credit: credit_of("KOR", 16, CreditSource::GeneralGovernment, 20, 50, 400, 58, 230, BankMandate::Independent),
    currency: currency_of("KOR", CurrencyRegime::Float, CurrencySource::Authored, false, 1440, CurrencySource::WorldBank),
    former_need: 30,
    sells_energy: false,

    forces: KitForces {
        officers: Officers {
            given: ["Jae-min", "Hyo-jin", "Sung-kyu", "Ki-tae", "Myung-hee", "Do-hyun", "Yong-jun", "Eun-soo"],
            family: ["Cha", "Ham", "Ma", "No", "Ok", "Ryu", "Son", "Wang",
                "Yang", "Jang", "Woo", "Shim"],
            family_first: true,
        },
        army: &[(FormationKind::Infantry, 50), (FormationKind::Armoured, 35), (FormationKind::Special, 15)],
        navy: &[(FormationKind::Escort, 65), (FormationKind::Submarine, 35)],
        air: &[(FormationKind::Fighter, 55), (FormationKind::Strike, 45)],
        doctrine: Some(Doctrine::Firepower), steps: 1,
        borders: &[],
        fronts: &[("PRK", Terrain::Mountains, "The armistice line")],
        winter: true,
    },
    nuclear: KitNuclear { force: None, civil: 62, treaty: true, test_ban: AccordStage::Member, sheltered: true },

    interests: &[
        interest("KOR", InterestKind::Rival, 3, "North Korea", "One people, two states and a demilitarised zone four kilometres wide.", &["PRK"]),
        interest("KOR", InterestKind::Partner, 3, "The alliance of 1953", "About thirty-seven thousand American soldiers are stationed in the country.", &["USA"]),
        interest("KOR", InterestKind::Partner, 2, "Trade with China", "A large and fast-growing market just across the Yellow Sea.", &["CHN"]),
        interest("KOR", InterestKind::Partner, 1, "Relations with Japan", "Close trade, a painful history and a dispute over two islets.", &["JPN"]),
        interest("KOR", InterestKind::Lifeline, 3, "Oil by sea", "Nearly nine tenths of the country's energy arrives by ship.", &["SAU", "ARE", "KWT", "IDN"]),
        interest("KOR", InterestKind::Ambition, 2, "Factories in South-East Asia", "Textile firms are moving production to countries with lower wages.", &["VNM", "IDN", "PHL", "THA", "KHM"]),
        interest("KOR", InterestKind::Ambition, 1, "Routes across Eurasia", "A railway through the North would connect Busan with Russia and Europe.", &["RUS", "MNG", "KAZ", "UZB"]),
    ],
    stakes: &[
        (FlashpointId::Korea, stake_of("KOR", Some(0), 3)),
        (FlashpointId::SouthChinaSea, stake_of("KOR", None, 1)),
    ],
    ties: &[
        ("PRK", Ties::Severed, "An armistice of 1953, no peace and no embassies."),
        ("CUB", Ties::Severed, "No diplomatic relations."),
        ("USA", Ties::Mission, "Large missions, shared bases and a treaty of 1953."),
    ],
    envoys: (["In-young", "Sook-hee", "Chan-woo", "Mi-kyung", "Tae-ho", "Ji-won"],
        ["Baek", "Chae", "Gong", "Joo", "Min", "Pyeon"], true),
    infamy: 0,
    city: "Seoul",

    provinces: &[
        province("seoul", "Seoul", 213, 214, 80, 1, false, [1270, 376], &[Services, Electronics, Pharma, Consumer],
            &["KOR-2497"]),
        province("incheon", "Incheon", 54, 48, 74, 0, true, [1267, 375], &[Machinery, Steel, Vehicles],
            &["KOR-2495"]),
        province("gyeonggi", "Gyeonggi", 195, 208, 74, 0, true, [1272, 374], &[Electronics, Vehicles, Machinery, Pharma],
            &["KOR-2498"]),
        province("gangwon", "Gangwon", 32, 26, 52, 0, true, [1283, 377], &[Coal, Grain],
            &["KOR-2496"]),
        province("north_chungcheong", "North Chungcheong", 32, 35, 64, 0, false, [1277, 368], &[Electronics, Chemicals, Pharma],
            &["KOR-2494"]),
        province("south_chungcheong", "Daejeon and South Chungcheong", 70, 72, 66, 0, true, [1270, 364], &[Chemicals, Oil, Services, Grain],
            &["KOR-2502", "KOR-2503", "KOR-5129"]),
        province("north_jeolla", "North Jeolla", 41, 33, 58, 2, true, [1272, 357], &[Grain, Consumer],
            &["KOR-2499"]),
        province("south_jeolla", "Gwangju and South Jeolla", 73, 72, 60, 4, true, [1269, 349], &[Steel, Chemicals, Grain, Oil],
            &["KOR-2506", "KOR-2500"]),
        province("north_gyeongsang", "Daegu and North Gyeongsang", 113, 101, 66, 1, true, [1288, 363], &[Steel, Electronics, Consumer],
            &["KOR-2509", "KOR-2504"]),
        province("busan", "Busan", 79, 61, 74, 1, true, [1291, 352], &[Consumer, Machinery, Services],
            &["KOR-2507"]),
        province("ulsan", "Ulsan", 22, 51, 74, 2, true, [1293, 355], &[Vehicles, Machinery, Oil, Chemicals],
            &["KOR-2508"]),
        province("south_gyeongsang", "South Gyeongsang", 65, 70, 66, 0, true, [1282, 354], &[Machinery, Vehicles, Arms],
            &["KOR-2505"]),
        province("jeju", "Jeju", 11, 9, 60, 1, true, [1265, 334], &[Services, Grain],
            &["KOR-2510"]),
    ],
    brief: PowerBrief {
        challenge: 2,
        appeal: "A leading maker of chips and ships, with a hostile neighbour less than an hour from the capital.",
        problems: [
            "Artillery within reach of the capital",
            "Conglomerates burdened with debt",
            "Your partner may leave before the April vote",
        ],
        plan: [
            "Talk to the North, but keep up defences",
            "Finish the reforms while exports grow",
            "Build a fast national internet network",
        ],
    },
};
