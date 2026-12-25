//! Egypt on 1 January 2000: Hosni Mubarak in his fourth term, confirmed by referendum in
//! September 1999, a ruling party that holds nine seats in ten, a law of emergency since
//! 1981, a pound tied to the dollar and peace with Israel since 1979. Sources are in
//! `docs/playable-countries.md`; numbers that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "EGY",
    home: "north_africa",
    template: "PRK",
    facts: PowerFacts {
        name: "Egypt",
        capital: "Cairo",
        // A presidency filled by a referendum on one name; see the page on added countries.
        regime: "personalist",
        executive: "Hosni Mubarak",
        office: "President",
        currency: "EGP",
        population: 73_083_284,
        gdp: 99_838,
        gdp_published: "99838543960.0763",
        tax: 21, services: 6, welfare: 3,
        energy: 118, food: 76, capacity: 54, approval: 52,
        at: [31, 30],
        territorial_form: "delegated_unitary",
    },
    parties: &[
        KitParty {
            profile: profile("EGY:ndp", 10, 20, 640),
            name: "National Democratic Party", leader: "Hosni Mubarak",
            ideology: "national_conservatism", seats: 92,
            speaks_for: &[Who::Business, Who::CivilService, Who::Security],
            wants: Some([(2, 16, 26), (3, 5, 9), (3, 2, 5)]),
        },
        KitParty {
            profile: profile("EGY:independents", 5, 25, 160),
            name: "Independents", leader: "Collective leadership",
            ideology: "local_interests", seats: 4,
            speaks_for: &[Who::Farmers, Who::Faith],
            wants: Some([(3, 14, 26), (3, 6, 11), (3, 4, 9)]),
        },
        KitParty {
            profile: profile("EGY:wafd", 35, 0, 90),
            name: "New Wafd Party", leader: "Fouad Serageddin",
            ideology: "liberalism", seats: 2,
            speaks_for: &[Who::Professionals, Who::Business],
            wants: Some([(3, 14, 24), (3, 5, 9), (2, 2, 5)]),
        },
        KitParty {
            profile: profile("EGY:tagammu", -45, -25, 60),
            name: "Tagammu Party", leader: "Collective leadership",
            ideology: "democratic_socialism", seats: 1,
            speaks_for: &[Who::Labour, Who::Civic],
            wants: Some([(3, 22, 34), (4, 7, 12), (4, 4, 8)]),
        },
        KitParty {
            profile: profile("EGY:nasserist", -35, 15, 50),
            name: "Arab Democratic Nasserist Party", leader: "Diaa al-Din Dawud",
            ideology: "national_conservatism", seats: 1,
            speaks_for: &[Who::Labour, Who::Farmers],
            wants: Some([(2, 20, 32), (3, 6, 11), (3, 3, 7)]),
        },
    ],
    suspended: &[("Muslim Brotherhood", (15, 70))],
    coalition: &["EGY:ndp"],
    profile: KitNation {
        color: [200, 172, 110],
        army: 50, navy: 11, air: 25, envoys: 3, prestige: 40, assertiveness: 20,
        neighbours: &[],
        trait_name: "Centre of the Arab World",
        trait_text: "Egyptian films, books and diplomacy carry influence throughout the Arab world.",
        trait_effects: &[(E::InfluenceGain, 15), (E::EnvoyEffect, 6)],
    },
    relations: &[
        ("BRA", 12, &[]), ("CHN", 22, &[]), ("CUB", 12, &[]),
        ("DEU", 28, &[]), ("FRA", 36, &[]), ("GBR", 26, &[]),
        ("IND", 22, &[]), ("IRN", -26, &[]), ("JPN", 24, &[]),
        ("MMR", 0, &[]), ("PRK", 16, &[]), ("RUS", 18, &[]), ("SAU", 46, &[]),
        ("USA", 46, &[]), ("ZAF", 16, &[]),
        ("ITA", 32, &[]), ("TUR", 12, &[]), ("PAK", 14, &[]), ("FIN", 14, &[]),
        ("POL", 14, &[]), ("UKR", 16, &[]), ("KOR", 14, &[]), ("CAN", 24, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "The Toshka Project", icon: "drop",
            text: "Irrigate a second valley in the western desert with water pumped from Lake Nasser.",
            effects: &[(E::FoodCapacity, 8, None), (E::Prestige, 3, None)],
        },
        KitAgenda {
            name: "Arab Leadership", icon: "buildings",
            text: "Lead the twenty-two members of the Arab League from its headquarters in Cairo.",
            effects: &[(E::RegionInfluence, 8, Some("middle_east")), (E::Prestige, 4, None)],
        },
        KitAgenda {
            name: "Jobs for the Young", icon: "grains",
            text: "Create work for the half a million young people who enter the labour market each year.",
            effects: &[(E::Income, 16, None), (E::PublicMood, 2, None)],
        },
    ],
    leanings: &[
        ("SDN", 14), ("LBY", 14), ("JOR", 10), ("LBN", 8), ("SYR", 8), ("YEM", 10), ("KWT", 6),
        ("ERI", 6), ("SOM", 6), ("UGA", 4), ("ETH", 10),
    ],

    politics: Opening {
        country: "EGY",
        power: [14, 6, 10, 10, 25, 17, 14, 4],
        coalition: &[Who::Business, Who::Security, Who::CivilService],
        laws: [
            S::ApprovedLists, S::LicensedPress, S::SecretPolice, S::NationalService, S::GuidedMarket,
            S::ProtectedMarkets, S::ConsumptionTax, S::OfficialUnions, S::SocialInsurance,
            S::NationalSchools, S::ClosedBorders, S::ExtractFirst,
        ],
        unrest: 22, grievances: 8, loyalty: 64, succession: 34,
        groups: [
            "New Town Developers", "Federation of Mill Unions", "Delta Growers", "Lawyers' and Doctors' Syndicates",
            "The Officers' Club", "The Great Office Block", "Mosques, Monasteries and Charities", "Rights Centres",
        ],
        given: ["Amin", "Dalia", "Essam", "Hoda", "Magdi", "Nadia", "Sherif", "Wafaa"],
        family: ["Abaza-Fahim", "Bishara", "Damanhouri", "El-Gindi", "Gaballah", "Minyawi", "Qenawi", "Zeitoun"],
    },
    modern_laws: [
        S::LimitedReview, S::NationalHealth, S::StateMonopoly, S::FixedAnchor, S::BulkCollection,
        S::QuietFavours, S::LandMarket, S::TraditionalFamily, S::AppointedGovernors, S::StatePension,
    ],
    society: social("EGY", [16, 27, 8, 7, 7, 14, 4, 3, 3, 11], [66, 12], 32),
    names: Names {
        country: "EGY",
        given: ["Abeer", "Basma", "Fathi", "Galal", "Heba", "Karim", "Marwa", "Samir", "Yousra", "Ziad"],
        family: ["Abdel-Wahid", "Boulos", "El-Banhawi", "Farghaly", "Ghoneimy", "Iskander", "Mansoury", "Rizkalla", "Shaarani", "Tantaoui"],
    },
    regions: &[
        part("Cairo and Giza", 20, 10, -20, &[("EGY:wafd", 20), ("EGY:tagammu", 20)]),
        part("Alexandria", 6, 5, 5, &[("EGY:tagammu", 10)]),
        part("The Delta", 42, -5, 15, &[("EGY:wafd", 15), ("EGY:nasserist", 15)]),
        part("Upper Egypt", 28, -10, 30, &[("EGY:independents", 30)]),
        part("The Canal and the Frontiers", 4, 0, 10, &[("EGY:wafd", 20)]),
    ],
    terms: &[
        term(ElectedOffice::Lower, (2000, 10, 18), 5, 100),
        term(ElectedOffice::Circle, (2005, 10, 1), 6, 100),
    ],
    houses: &[
        house(ChamberKind::Lower, "People's Assembly", 454, ChamberPower::Equal, 12, &[
            ("EGY:ndp", 416), ("EGY:independents", 14), ("EGY:wafd", 6), ("EGY:tagammu", 5), ("EGY:nasserist", 1),
        ]),
        house(ChamberKind::Consultative, "Shura Council", 264, ChamberPower::Advisory, 12, &[("EGY:ndp", 88)]),
    ],
    ballot: BallotSystem::TwoRound,
    threshold: 0,
    turnout: 48,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "EGY", crews: 2, openness: 88, growth: 36, science: 22,
        levels: [10, 6, 0, 1, 27, 6, 5, 3, 2, 1, 3, 22, 2, 3], deposits: [12, 14, 0, 4],
        needs: [250, 180, 15, 25, 1040, 140, 130, 170, 110, 110, 100, 540, 60, 150],
        techs: &["precision_engineering", "combined_cycle", "guided_weapons", "trunk_routes", "high_yield_seeds",
            "mass_schooling", "combined_arms", "radar_networks", "signals_intelligence", "modern_pharmacology",
            "packet_networks"],
        taste: &[Gas, Consumer, Grain, Chemicals],
    },
    character: character_of("EGY", &[TechBranch::Food, TechBranch::Transport, TechBranch::Energy],
        &[ResearchFocus::GrandProjects, ResearchFocus::BorrowAndImprove],
        &["drip_irrigation", "cheap_solar", "climate_proof_harvests"],
        &["great_port", "desalination_works", "power_spine", "motorway_ring"]),
    habits: ResearchHabits { carriers: false, fast_trains: true, engineered_crops: true, new_reactors: true },
    credit: credit_of("EGY", 73, CreditSource::GeneralGovernment, 38, 90, 260, 54, 270, BankMandate::Controlled),
    currency: currency_of("EGY", CurrencyRegime::Peg, CurrencySource::Authored, false, 1670, CurrencySource::WorldBank),
    former_need: 6,
    sells_energy: true,

    forces: KitForces {
        officers: Officers {
            given: ["Adel", "Ashraf", "Hatem", "Mervat", "Nabil", "Osama", "Safwat", "Tamer"],
            family: ["Abul-Ela", "Badrawi", "Dessouki", "El-Leithy", "Fikry", "Gomaa", "Hegazy", "Khattab",
                "Metwally", "Nasr-Allah", "Shalaby", "Wahba"],
            family_first: false,
        },
        army: &[(FormationKind::Infantry, 50), (FormationKind::Armoured, 40), (FormationKind::Special, 10)],
        navy: &[(FormationKind::Escort, 70), (FormationKind::Submarine, 30)],
        air: &[(FormationKind::Fighter, 60), (FormationKind::Strike, 40)],
        doctrine: Some(Doctrine::Firepower), steps: 1,
        borders: &["LBY", "SDN", "ISR"],
        fronts: &[],
        winter: false,
    },
    nuclear: KitNuclear { force: None, civil: 14, treaty: true, test_ban: AccordStage::Signed, sheltered: false },

    interests: &[
        interest("EGY", InterestKind::Lifeline, 3, "The Nile", "Nearly all of Egypt's water comes from countries upstream.", &["SDN", "ETH", "UGA"]),
        interest("EGY", InterestKind::SecurityZone, 3, "Security in the Sinai", "The peninsula was the scene of four wars before the peace treaty with Israel.", &["ISR", "JOR"]),
        interest("EGY", InterestKind::Partner, 3, "The American alliance", "Military aid, equipment and joint exercises since the peace treaty.", &["USA"]),
        interest("EGY", InterestKind::Partner, 2, "Partners in the Gulf", "Workers' wages, tourists and loans come from the Gulf states.", &["SAU", "KWT", "ARE"]),
        interest("EGY", InterestKind::Ambition, 2, "Leadership among Arabs", "The Arab League meets in Cairo, and Egypt seeks to guide its policy.", &["LBN", "SYR", "YEM", "LBY"]),
        interest("EGY", InterestKind::Rival, 1, "Tehran", "The two states have had no full diplomatic relations for twenty years.", &["IRN"]),
    ],
    stakes: &[
        (FlashpointId::Levant, stake_of("EGY", None, 3)),
        (FlashpointId::Gulf, stake_of("EGY", Some(0), 1)),
        (FlashpointId::Horn, stake_of("EGY", None, 2)),
    ],
    ties: &[
        ("IRN", Ties::Interests, "No full relations for twenty years; each side keeps an interests section in the other's capital."),
        ("USA", Ties::Mission, "Large missions, military aid and joint exercises."),
    ],
    envoys: (["Aida", "Hisham", "Laila", "Mourad", "Nevine", "Raouf"],
        ["Abdel-Nour", "Doss-Fahmy", "El-Kashef", "Sabet", "Talaat", "Wissa"], false),
    infamy: 4,
    city: "Cairo",

    // Shares of the people follow the census of 1996. No source gives output by
    // governorate for 2000: the second column is authored.
    provinces: &[
        province("cairo", "Cairo", 115, 240, 60, 3, false, [314, 301], &[Services, Steel, Vehicles],
            &["EGY-1533"]),
        province("giza", "Giza", 81, 95, 54, 4, false, [291, 285], &[Consumer, Electronics],
            &["EGY-1544"]),
        province("south_delta", "The Southern Delta", 102, 75, 46, 4, false, [310, 304], &[Consumer, Grain],
            &["EGY-1534", "EGY-1532"]),
        province("alexandria", "Alexandria", 56, 104, 58, 3, true, [298, 310], &[Chemicals, Steel, Pharma],
            &["EGY-1543"]),
        province("west_delta", "Beheira and Kafr el-Sheikh", 105, 66, 42, 3, true, [304, 309], &[Grain, Gas],
            &["EGY-1541", "EGY-1547"]),
        province("gharbia", "Gharbia", 57, 48, 48, 5, false, [310, 308], &[Consumer],
            &["EGY-1530"]),
        province("dakahlia", "Dakahlia and Damietta", 87, 66, 46, 3, true, [314, 311], &[Grain, Gas, Consumer],
            &["EGY-1537", "EGY-1539"]),
        province("sharqia", "Sharqia", 72, 52, 44, 3, false, [317, 307], &[Grain, Machinery],
            &["EGY-1535"]),
        province("canal", "The Canal Cities", 27, 62, 60, 2, true, [322, 304], &[Services, Oil, Chemicals],
            &["EGY-1538", "EGY-1531", "EGY-1536"]),
        province("sinai", "Sinai", 5, 18, 34, 6, true, [338, 294], &[Oil, Services],
            &["EGY-1558", "EGY-1557"]),
        province("middle_egypt", "Middle Egypt", 120, 66, 36, 7, false, [306, 283], &[Grain, Metals],
            &["EGY-1542", "EGY-1546", "EGY-1545"]),
        province("asyut", "Asyut and Sohag", 100, 42, 32, 9, false, [314, 269], &[Grain],
            &["EGY-1549", "EGY-1552"]),
        province("upper_egypt", "Qena, Luxor and Aswan", 64, 40, 36, 6, false, [327, 233], &[Grain, Metals, Services],
            &["EGY-1551", "EGY-5494", "EGY-1548"]),
        province("western_desert", "The Western Desert", 6, 10, 26, 2, true, [272, 272], &[Oil, Gas, Metals],
            &["EGY-1540", "EGY-1550"]),
        province("red_sea", "The Red Sea Coast", 3, 16, 36, 1, true, [338, 256], &[Oil, Services],
            &["EGY-1556"]),
    ],
    brief: PowerBrief {
        challenge: 2,
        appeal: "The most populous Arab country, with control of the Suez Canal and an ageing president without a named successor.",
        problems: [
            "Defending the pound uses up reserves",
            "Emergency law and no clear successor",
            "Poverty and tension in Upper Egypt",
        ],
        plan: [
            "Settle the exchange rate before reserves run low",
            "Decide how free the autumn 2000 vote will be",
            "Seek an agreement on the Nile waters",
        ],
    },
};
