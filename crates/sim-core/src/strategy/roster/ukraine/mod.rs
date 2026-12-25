//! Ukraine on 1 January 2000: President Leonid Kuchma seven weeks after his re-election, a
//! reforming cabinet ten days old, a parliament about to split in two, gas debts, wages
//! paid in goods, and the inheritance of a much larger army.
//!
//! All twenty-seven divisions are Ukraine's, Crimea and Sevastopol among them. The
//! outline files give those two the codes `RUS-283` and `RUS-5482`, because their makers
//! draw lines of control of a later date. That is a file name and says nothing about whose
//! land it is. Sources are in `docs/playable-countries.md`; numbers that measure play are
//! authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "UKR",
    home: "eurasia",
    template: "RUS",
    facts: PowerFacts {
        name: "Ukraine",
        capital: "Kyiv",
        regime: "semi_presidential",
        executive: "Leonid Kuchma",
        office: "President",
        currency: "UAH",
        population: 49_556_660,
        gdp: 32_375,
        gdp_published: "32375083934.82",
        tax: 30, services: 5, welfare: 3,
        energy: 72, food: 112, capacity: 56, approval: 41,
        at: [31, 50],
        territorial_form: "delegated_unitary",
    },
    parties: &[
        KitParty {
            profile: profile("UKR:centre", 20, 10, 290),
            name: "The Presidential Centre", leader: "Collective leadership",
            ideology: "centrism", seats: 41,
            speaks_for: &[Who::Business, Who::CivilService],
            wants: Some([(3, 14, 26), (2, 6, 10), (2, 3, 6)]),
        },
        KitParty {
            profile: profile("UKR:kpu", -65, 20, 270),
            name: "Communist Party", leader: "Petro Symonenko",
            ideology: "communism", seats: 30,
            speaks_for: &[Who::Labour, Who::Farmers],
            wants: Some([(4, 28, 42), (4, 8, 14), (4, 5, 10)]),
        },
        KitParty {
            profile: profile("UKR:rukh", 30, 25, 110),
            name: "People's Movement", leader: "Hennadiy Udovenko",
            ideology: "national_conservatism", seats: 12,
            speaks_for: &[Who::Civic, Who::Professionals],
            wants: Some([(2, 16, 26), (3, 7, 11), (2, 3, 6)]),
        },
        KitParty {
            profile: profile("UKR:spu", -45, -5, 90),
            name: "Socialist Party", leader: "Oleksandr Moroz",
            ideology: "democratic_socialism", seats: 9,
            speaks_for: &[Who::Farmers, Who::Labour],
            wants: Some([(3, 24, 36), (3, 8, 13), (4, 5, 9)]),
        },
        KitParty {
            profile: profile("UKR:batkivshchyna", 0, 15, 75),
            name: "Batkivshchyna", leader: "Yulia Tymoshenko",
            ideology: "social_democracy", seats: 8,
            speaks_for: &[Who::Professionals, Who::Farmers],
            wants: Some([(3, 14, 25), (3, 7, 11), (3, 4, 8)]),
        },
    ],
    suspended: &[],
    coalition: &["UKR:centre"],
    profile: KitNation {
        color: [214, 184, 72],
        army: 44, navy: 8, air: 26, envoys: 3, prestige: 26, assertiveness: 8,
        neighbours: &["RUS", "POL"],
        trait_name: "The Breadbasket",
        trait_text: "Some of the world's most fertile soil and the main gas pipelines to Europe.",
        trait_effects: &[(E::Income, 8), (E::EnvoyEffect, 6)],
    },
    relations: &[
        ("BRA", 8, &[]), ("CHN", 20, &[]), ("CUB", 14, &[]), ("DEU", 26, &[]), ("FRA", 20, &[]),
        ("GBR", 24, &[]), ("IND", 18, &[]), ("IRN", 6, &[]), ("JPN", 14, &[]), ("MMR", 0, &[]),
        ("PRK", 0, &[]), ("RUS", 24, &[Pact::Nonaggression, Pact::Trade]), ("SAU", 2, &[]),
        ("USA", 32, &[]), ("ZAF", 8, &[]), ("ITA", 24, &[]), ("TUR", 22, &[]), ("PAK", 14, &[]),
        ("POL", 36, &[Pact::Nonaggression]),
    ],
    agendas: [
        KitAgenda {
            name: "Settle the Gas Debt", icon: "receipt",
            text: "Agree on the disputed debt with Russia and pay for energy in money, not in goods.",
            effects: &[(E::EnergyCapacity, 5, None), (E::Income, 12, None)],
        },
        KitAgenda {
            name: "Balance East and West", icon: "compass",
            text: "Keep good relations with both Russia and the West while gaining from each.",
            effects: &[(E::EnvoyEffect, 8, None), (E::Prestige, 4, None)],
        },
        KitAgenda {
            name: "Land for the Farmers", icon: "grains",
            text: "The collective farms were dissolved by decree. Now the land must be shared out.",
            effects: &[(E::FoodCapacity, 8, None), (E::PublicMood, 1, None)],
        },
    ],
    leanings: &[
        ("MDA", 18), ("GEO", 14), ("AZE", 10), ("UZB", 6), ("BLR", 14), ("KAZ", 6), ("HUN", 6),
        ("SVK", 6), ("LTU", 6), ("ROU", 2),
    ],

    politics: Opening {
        country: "UKR",
        power: [24, 12, 11, 10, 14, 19, 4, 6],
        coalition: &[Who::Business, Who::Security, Who::CivilService],
        laws: [
            S::OpenBallot, S::LicensedPress, S::NationalPolice, S::NationalService, S::GuidedMarket,
            S::ManagedTrade, S::ProgressiveTax, S::OfficialUnions, S::SocialInsurance,
            S::NationalSchools, S::ClosedBorders, S::ExtractFirst,
        ],
        unrest: 22, grievances: 6, loyalty: 54, succession: 55,
        groups: [
            "Regional Business Groups", "Miners' and Steel Unions", "Large Farm Managers", "Union of Engineers",
            "General Staff and Officers", "Presidential Administration", "Council of Churches and Faiths", "Writers and Memory Societies",
        ],
        given: ["Bohdan", "Halyna", "Ostap", "Lesia", "Taras", "Oksana", "Yevhen", "Zoia"],
        family: ["Barvinchenko", "Dovzhuk", "Horobets", "Kalynenko", "Lototiuk", "Perebyinis", "Sahaidak", "Vyshnia"],
    },
    modern_laws: [
        S::LimitedReview, S::NationalHealth, S::StateMonopoly, S::IndependentBank, S::BulkCollection,
        S::QuietFavours, S::StateLand, S::EqualRights, S::AppointedGovernors, S::StatePension,
    ],
    society: social("UKR", [24, 17, 10, 10, 3, 13, 4, 12, 3, 4], [25, 22], 27),
    names: Names {
        country: "UKR",
        given: ["Artem", "Bohdana", "Dmytro", "Emine", "Hryhorii", "Ivanna", "Maksym", "Nadiia", "Solomiia", "Vasyl"],
        family: ["Chornovolenko", "Dudnyk", "Haidamaka", "Kovbasiuk", "Mriia", "Oliinyk", "Pidhirna", "Skoropad", "Tkachuk", "Zozulia"],
    },
    regions: &[
        part("Kyiv", 9, 15, -20, &[("UKR:rukh", 15), ("UKR:kpu", -35), ("UKR:centre", 10)]),
        part("Galicia, Volhynia and the Carpathians", 19, 10, 25, &[("UKR:rukh", 120), ("UKR:kpu", -70), ("UKR:spu", -30)]),
        part("The Centre", 24, -20, 5, &[("UKR:spu", 65), ("UKR:batkivshchyna", 15)]),
        part("Kharkiv and the Dnipro Bend", 18, 0, -5, &[("UKR:batkivshchyna", 45), ("UKR:kpu", 5)]),
        part("Donbas", 15, -30, 0, &[("UKR:kpu", 30), ("UKR:rukh", -65), ("UKR:centre", 5)]),
        part("The South and Crimea", 15, -15, 0, &[("UKR:kpu", 25), ("UKR:rukh", -30)]),
    ],
    terms: &[
        term(ElectedOffice::Lower, (2002, 3, 31), 4, 100),
        term(ElectedOffice::Regional, (2002, 3, 31), 4, 100),
        term(ElectedOffice::Presidency, (2004, 10, 31), 5, 100),
    ],
    houses: &[house(ChamberKind::Lower, "Verkhovna Rada", 450, ChamberPower::Equal, 10, &[])],
    ballot: BallotSystem::Mixed,
    threshold: 40,
    turnout: 71,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "UKR", crews: 2, openness: 95, growth: 34, science: 38,
        levels: [2, 6, 15, 13, 25, 11, 22, 9, 3, 3, 1, 13, 2, 8], deposits: [3, 10, 26, 26],
        needs: [240, 380, 190, 60, 640, 150, 140, 230, 120, 120, 80, 500, 70, 150],
        techs: &["precision_engineering", "guided_weapons", "advanced_alloys", "trunk_routes", "high_yield_seeds",
            "mass_schooling", "sounding_rockets", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Steel, Grain, Gas, Arms],
    },
    character: character_of("UKR", &[TechBranch::Food, TechBranch::Computing, TechBranch::Land],
        &[ResearchFocus::DefenceLaboratories, ResearchFocus::BorrowAndImprove],
        &["precision_farming", "unmanned_aircraft", "cloud_platforms"],
        &["power_spine", "great_port", "seed_vault"]),
    habits: ResearchHabits { carriers: false, fast_trains: false, engineered_crops: false, new_reactors: true },
    credit: credit_of("UKR", 59, CreditSource::GeneralGovernment, 65, 75, 320, 32, 2820, BankMandate::Independent),
    currency: currency_of("UKR", CurrencyRegime::Managed, CurrencySource::Authored, true, 350, CurrencySource::WorldBank),
    former_need: 3,
    sells_energy: false,

    forces: KitForces {
        officers: Officers {
            given: ["Borys", "Danylo", "Fedir", "Iryna", "Kostiantyn", "Mykola", "Roman", "Stepan"],
            family: ["Bilokin", "Cherniavets", "Doroshko", "Hnatenko", "Kryvonis", "Lysenchuk", "Nalyvaiko",
                "Onyshchak", "Rohach", "Storozhuk", "Vernyhora", "Zalizniak"],
            family_first: false,
        },
        army: &[(FormationKind::Armoured, 40), (FormationKind::Infantry, 35), (FormationKind::Infantry, 15), (FormationKind::Special, 10)],
        navy: &[(FormationKind::Escort, 100)],
        air: &[(FormationKind::Fighter, 60), (FormationKind::Strike, 40)],
        doctrine: Some(Doctrine::Depth), steps: 1,
        borders: &["BLR", "MDA", "ROU", "HUN", "SVK"],
        fronts: &[
            ("RUS", Terrain::Plains, "The Donets front"),
            ("POL", Terrain::Plains, "The Bug front"),
        ],
        winter: true,
    },
    nuclear: KitNuclear { force: None, civil: 62, treaty: true, test_ban: AccordStage::Signed, sheltered: false },

    interests: &[
        interest("UKR", InterestKind::SecurityZone, 3, "Moldova and the northern border", "An unsettled conflict in Moldova and a long, wooded border with Belarus.", &["MDA", "BLR"]),
        interest("UKR", InterestKind::Lifeline, 3, "Gas from the east", "Ukraine depends on gas from Russia and Turkmenistan and earns money from its transit.", &["RUS", "TKM"]),
        interest("UKR", InterestKind::Partner, 2, "The western capitals", "They gave security assurances in Budapest in 1994 when Ukraine gave up nuclear arms.", &["USA", "GBR", "DEU"]),
        interest("UKR", InterestKind::Partner, 2, "Partnership with Poland", "Poland is the most direct route to closer ties with Europe.", &["POL"]),
        interest("UKR", InterestKind::Ambition, 2, "Partners around the Black Sea", "Four states that also want trade and energy routes independent of Moscow.", &["GEO", "AZE", "MDA", "UZB"]),
        interest("UKR", InterestKind::Ambition, 1, "Neighbours on the Danube", "Minorities on both sides of the borders and a dispute over a small island.", &["ROU", "HUN", "SVK"]),
    ],
    stakes: &[
        (FlashpointId::Balkans, stake_of("UKR", None, 1)),
        (FlashpointId::Caucasus, stake_of("UKR", None, 1)),
    ],
    ties: &[
        ("RUS", Ties::Mission, "Large missions, shared pipelines and a Russian fleet that rents its base at Sevastopol."),
        ("USA", Ties::Mission, "A large mission since the last warhead left in 1996."),
        ("POL", Ties::Mission, "Consulates along the whole border and a joint peacekeeping battalion."),
    ],
    envoys: (["Ahafiia", "Denys", "Kateryna", "Lev", "Orysia", "Yaroslav"],
        ["Berehovyi", "Chaika", "Fedorovych", "Kropyva", "Levytska", "Zhuravel"], false),
    infamy: 0,
    city: "Kyiv",

    provinces: &[
        province("kyiv", "Kyiv", 92, 148, 52, 0, false, [305, 504], &[Services, Machinery, Consumer],
            &["UKR-4826", "UKR-321"]),
        province("donbas", "Donbas", 151, 158, 50, 3, true, [378, 480], &[Coal, Steel, Chemicals],
            &["UKR-327", "UKR-329"]),
        province("dnipro", "Dnipropetrovsk", 74, 98, 50, 1, false, [350, 485], &[Steel, Metals, Arms],
            &["UKR-326"]),
        province("zaporizhzhia", "Zaporizhzhia", 40, 63, 50, 0, true, [351, 478], &[Steel, Machinery, Electronics],
            &["UKR-331"]),
        province("kharkiv", "Kharkiv", 60, 68, 48, 0, false, [362, 500], &[Machinery, Arms, Gas],
            &["UKR-328"]),
        province("odesa", "Odesa", 51, 45, 48, 0, true, [307, 465], &[Services, Chemicals, Grain],
            &["UKR-322"]),
        province("black_sea", "Mykolaiv and Kherson", 50, 43, 42, 0, true, [320, 470], &[Machinery, Grain, Metals],
            &["UKR-284", "UKR-4827"]),
        // The two file codes begin with another country's letters; the land is Ukraine's.
        province("crimea", "Crimea and Sevastopol", 50, 41, 42, 2, true, [341, 450], &[Chemicals, Consumer, Grain],
            &["RUS-283", "RUS-5482"]),
        province("poltava", "Poltava and Kirovohrad", 57, 56, 42, 0, false, [346, 496], &[Gas, Oil, Grain, Vehicles],
            &["UKR-330", "UKR-320"]),
        province("siversk", "Chernihiv and Sumy", 53, 44, 38, 0, false, [348, 509], &[Grain, Machinery, Oil],
            &["UKR-285", "UKR-325"]),
        province("central", "Vinnytsia and Cherkasy", 66, 59, 40, 0, false, [285, 492], &[Grain, Chemicals, Consumer],
            &["UKR-323", "UKR-319"]),
        province("podolia", "Podolia and Zhytomyr", 82, 58, 36, 1, false, [270, 494], &[Grain, Consumer],
            &["UKR-290", "UKR-292", "UKR-324"]),
        province("galicia", "Lviv and Volhynia", 100, 70, 42, 1, false, [240, 498], &[Gas, Consumer, Chemicals, Coal],
            &["UKR-291", "UKR-318", "UKR-286"]),
        province("carpathians", "The Carpathians and Bukovina", 74, 49, 34, 1, false, [247, 489], &[Chemicals, Oil, Consumer],
            &["UKR-289", "UKR-293", "UKR-288"]),
    ],
    brief: PowerBrief {
        challenge: 3,
        appeal: "The largest country wholly in Europe, with rich farmland, a space industry and heavy dependence on Russian gas.",
        problems: [
            "Gas debts and very low reserves",
            "Business groups dominate politics",
            "A parliament without a steady majority",
        ],
        plan: [
            "Settle the gas debt before winter",
            "Pay overdue wages and make mines safer",
            "Choose between East and West, or balance both",
        ],
    },
};
