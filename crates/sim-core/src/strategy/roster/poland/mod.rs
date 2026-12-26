//! Poland on 1 January 2000: Jerzy Buzek's coalition of Solidarity's political wing and
//! the liberals, a president from the other camp with a veto, ten months in the Atlantic
//! alliance, two years into talks with the European Union, and sixteen new voivodeships.
//! Sources are in `docs/playable-countries.md`; numbers that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "POL",
    home: "europe",
    template: "FRA",
    facts: PowerFacts {
        name: "Poland",
        capital: "Warsaw",
        regime: "semi_presidential",
        executive: "Jerzy Buzek",
        office: "Prime Minister",
        currency: "PLN",
        population: 38_258_629,
        gdp: 172_953,
        gdp_published: "172953527033",
        tax: 26, services: 8, welfare: 5,
        energy: 90, food: 104, capacity: 68, approval: 37,
        at: [21, 52],
        territorial_form: "decentralized_unitary",
    },
    parties: &[
        KitParty {
            profile: profile("POL:aws", 0, 45, 235),
            name: "Solidarity Electoral Action", leader: "Marian Krzaklewski",
            ideology: "conservatism", seats: 44,
            speaks_for: &[Who::Faith, Who::Labour],
            wants: Some([(3, 20, 30), (3, 7, 11), (3, 4, 7)]),
        },
        KitParty {
            profile: profile("POL:sld", -15, -35, 330),
            name: "Democratic Left Alliance", leader: "Leszek Miller",
            ideology: "social_democracy", seats: 36,
            speaks_for: &[Who::CivilService, Who::Labour, Who::Civic],
            wants: Some([(3, 24, 34), (3, 8, 12), (4, 5, 8)]),
        },
        KitParty {
            profile: profile("POL:uw", 45, -30, 115),
            name: "Freedom Union", leader: "Leszek Balcerowicz",
            ideology: "liberalism", seats: 13,
            speaks_for: &[Who::Business, Who::Professionals],
            wants: Some([(5, 15, 25), (2, 6, 10), (3, 2, 5)]),
        },
        KitParty {
            profile: profile("POL:psl", -25, 30, 100),
            name: "Polish People's Party", leader: "Jarosław Kalinowski",
            ideology: "centrism", seats: 6,
            speaks_for: &[Who::Farmers],
            wants: Some([(2, 18, 28), (3, 7, 11), (3, 4, 8)]),
        },
        KitParty {
            profile: profile("POL:rop", 0, 60, 40),
            name: "Movement for Reconstruction", leader: "Jan Olszewski",
            ideology: "national_conservatism", seats: 1,
            speaks_for: &[Who::Security, Who::Faith],
            wants: Some([(2, 18, 29), (2, 6, 10), (2, 4, 7)]),
        },
    ],
    suspended: &[],
    coalition: &["POL:aws", "POL:uw"],
    profile: KitNation {
        color: [198, 104, 150],
        army: 28, navy: 6, air: 18, envoys: 3, prestige: 34, assertiveness: 14,
        neighbours: &["DEU", "RUS"],
        trait_name: "Experience of Reform",
        trait_text: "The country has rebuilt its cities, institutions and economy within living memory.",
        trait_effects: &[(E::Production, 2), (E::EnvoyEffect, 6)],
    },
    relations: &[
        ("BRA", 10, &[]), ("CHN", 8, &[]), ("CUB", -8, &[]),
        ("DEU", 46, &[Pact::Alliance, Pact::Trade]),
        ("FRA", 52, &[Pact::Alliance, Pact::Trade]),
        ("GBR", 46, &[Pact::Alliance, Pact::Trade]),
        ("IND", 14, &[]), ("IRN", 0, &[]), ("JPN", 24, &[]),
        ("MMR", -10, &[]), ("PRK", -14, &[]), ("RUS", -10, &[]), ("SAU", 6, &[]),
        ("USA", 60, &[Pact::Alliance]), ("ZAF", 12, &[]),
        ("ITA", 46, &[Pact::Alliance, Pact::Trade]),
        ("TUR", 50, &[Pact::Alliance]), ("PAK", 4, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "Join the European Union", icon: "flag",
            text: "Complete thirty-one chapters of negotiations while protecting farmers and industry.",
            effects: &[(E::Administration, 5, None), (E::Income, 8, None)],
        },
        KitAgenda {
            name: "Restructure Heavy Industry", icon: "factory",
            text: "Reduce losses in coal and steel without abandoning the towns that depend on them.",
            effects: &[(E::Income, 12, None), (E::Production, 2, None)],
        },
        KitAgenda {
            name: "An Active Eastern Policy", icon: "compass",
            text: "Support stable and independent neighbours between Poland and Russia.",
            effects: &[(E::RegionInfluence, 5, Some("eurasia")), (E::EnvoyEffect, 5, None)],
        },
    ],
    leanings: &[
        ("LTU", 22), ("CZE", 12), ("SVK", 14), ("HUN", 14), ("LVA", 8), ("EST", 8), ("BLR", 4),
        ("MDA", 4), ("GEO", 4),
    ],

    politics: Opening {
        country: "POL",
        power: [14, 18, 13, 12, 6, 11, 18, 8],
        coalition: &[Who::Labour, Who::Professionals, Who::Faith],
        laws: [
            S::ProportionalBallot, S::FreePress, S::NationalPolice, S::NationalService, S::SocialMarket,
            S::OpenTrade, S::ProgressiveTax, S::FreeUnions, S::SocialInsurance,
            S::NationalSchools, S::SkilledEntry, S::ExtractFirst,
        ],
        unrest: 16, grievances: 3, loyalty: 52, succession: 70,
        groups: [
            "Chamber of Enterprise", "Miners and Shipyard Workers", "Village Circles", "Institutes and Editors",
            "The Officers' Mess", "Voivodeship Offices", "Parishes and Pilgrims", "Clubs of the Intelligentsia",
        ],
        given: ["Bogusław", "Danuta", "Eligiusz", "Grażyna", "Ireneusz", "Lidia", "Przemysław", "Wiesława"],
        family: ["Brzozowiak", "Cieślarz", "Dąbek", "Górnik", "Jezierniak", "Modrzewiak", "Olszak", "Wierzba"],
    },
    modern_laws: [
        S::ConstitutionalCourt, S::HealthFunds, S::NationalChampion, S::IndependentBank, S::WarrantOnly,
        S::PublicFunding, S::LandMarket, S::TraditionalFamily, S::ElectedCouncils, S::PensionAccounts,
    ],
    society: social("POL", [23, 17, 13, 10, 6, 11, 5, 10, 1, 4], [60, 3], 43),
    names: Names {
        country: "POL",
        given: ["Agnieszka", "Błażej", "Cecylia", "Dobromir", "Ewelina", "Feliks", "Halina", "Kacper", "Ludwika", "Zbigniew"],
        family: ["Bielawiec", "Czarnota", "Drozdowicz", "Gajewiak", "Jaskółka", "Krasoń", "Lipowiec", "Mazurczak", "Sosnowicz", "Żurawiec"],
    },
    regions: &[
        part("Warsaw and Masovia", 14, 15, -10, &[("POL:uw", 45), ("POL:rop", 20)]),
        part("Silesia", 25, -5, -5, &[("POL:sld", 5), ("POL:psl", -45)]),
        part("Greater Poland and the North-west", 21, 5, -15, &[("POL:sld", 12), ("POL:uw", 10)]),
        part("Gdańsk and the Lakes", 11, 10, 0, &[("POL:uw", 15), ("POL:aws", 5)]),
        part("The Central Provinces", 13, -15, 10, &[("POL:sld", 12), ("POL:psl", 40), ("POL:uw", -25)]),
        part("The South-east", 16, -10, 40, &[("POL:aws", 25), ("POL:psl", 35), ("POL:sld", -20)]),
    ],
    terms: &[
        term(ElectedOffice::Presidency, (2000, 10, 8), 5, 100),
        term(ElectedOffice::Lower, (2001, 9, 23), 4, 100),
        term(ElectedOffice::Upper, (2001, 9, 23), 4, 100),
        term(ElectedOffice::Regional, (2002, 10, 27), 4, 100),
    ],
    houses: &[
        house(ChamberKind::Lower, "Sejm", 460, ChamberPower::Equal, 1, &[]),
        house(ChamberKind::Upper, "Senate", 100, ChamberPower::Delay, 5,
            &[("POL:aws", 51), ("POL:sld", 28), ("POL:uw", 8), ("POL:rop", 5), ("POL:psl", 3)]),
    ],
    ballot: BallotSystem::Proportional,
    threshold: 50,
    turnout: 48,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "POL", growth: 32, science: 30,
        levels: [1, 2, 15, 6, 13, 8, 9, 8, 7, 5, 2, 20, 3, 3],
        techs: &["precision_engineering", "packet_networks", "modern_pharmacology", "combined_cycle", "trunk_routes",
            "high_yield_seeds", "mass_schooling", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Consumer, Machinery, Coal, Vehicles],
    },
    character: character_of("POL", &[TechBranch::Industry, TechBranch::Transport, TechBranch::Computing],
        &[ResearchFocus::BorrowAndImprove, ResearchFocus::Universities],
        &["industrial_robotics", "cloud_platforms", "electric_vehicles"],
        &["motorway_ring", "rail_network", "science_city"]),
    habits: ResearchHabits { carriers: false, fast_trains: true, engineered_crops: false, new_reactors: true },
    credit: credit_of("POL", 39, CreditSource::GeneralGovernment, 45, 45, 310, 62, 990, BankMandate::Independent),
    currency: currency_of("POL", CurrencyRegime::Managed, CurrencySource::Authored, false, 1600, CurrencySource::WorldBank),
    former_need: 11,
    sells_energy: false,

    forces: KitForces {
        officers: Officers {
            given: ["Alojzy", "Bronisław", "Czesław", "Dariusz", "Gustaw", "Izabela", "Kazimierz", "Tadeusz"],
            family: ["Bagiński", "Chmielarz", "Dębiec", "Grabczyk", "Husarz", "Kossakowiak", "Leśniak",
                "Orlik", "Rogalak", "Sokoliński", "Turowicz", "Zawiejski"],
            family_first: false,
        },
        army: &[(FormationKind::Armoured, 45), (FormationKind::Infantry, 40), (FormationKind::Special, 15)],
        navy: &[(FormationKind::Submarine, 100)],
        air: &[(FormationKind::Strike, 100)],
        doctrine: Some(Doctrine::Firepower), steps: 1,
        borders: &["BLR", "LTU", "SVK", "CZE"],
        fronts: &[
            ("DEU", Terrain::Plains, "The Oder front"),
            ("RUS", Terrain::Plains, "The Masurian front"),
        ],
        winter: true,
    },
    nuclear: KitNuclear { force: None, civil: 6, treaty: true, test_ban: AccordStage::Member, sheltered: true },

    interests: &[
        interest("POL", InterestKind::SecurityZone, 3, "The eastern border", "Belarus and Lithuania lie between Poland and Russia, and their stability matters.", &["BLR", "LTU"]),
        interest("POL", InterestKind::Rival, 1, "Relations with Russia", "Moscow opposed Poland's entry into NATO and keeps troops in Kaliningrad.", &["RUS"]),
        interest("POL", InterestKind::Partner, 3, "The security guarantee", "The United States and Britain are seen as the most reliable allies.", &["USA", "GBR"]),
        interest("POL", InterestKind::Partner, 3, "Partners in Europe", "The three countries have met regularly since 1991. A third of Polish exports go to Germany.", &["DEU", "FRA"]),
        interest("POL", InterestKind::Partner, 3, "Allies in the south", "Italy and Turkey guard the southern part of the alliance.", &["ITA", "TUR"]),
        interest("POL", InterestKind::Ambition, 2, "The Visegrád Group", "Central European neighbours that also seek membership of the European Union.", &["CZE", "SVK", "HUN", "LTU"]),
        interest("POL", InterestKind::Ambition, 1, "The Baltic states", "Latvia and Estonia share Poland's concerns about Russia.", &["LVA", "EST"]),
        interest("POL", InterestKind::Lifeline, 2, "Imported oil and gas", "Coal is mined at home, but most oil and gas comes from the east.", &["RUS", "BLR", "NOR"]),
    ],
    stakes: &[
        (FlashpointId::Balkans, stake_of("POL", Some(1), 1)),
        (FlashpointId::Levant, stake_of("POL", None, 1)),
    ],
    ties: &[
        ("DEU", Ties::Mission, "Large missions on both sides of the Oder and the most important trading partner."),
        ("USA", Ties::Mission, "A new alliance and a large Polish community in Chicago."),
    ],
    envoys: (["Apolonia", "Gracjan", "Kornelia", "Marcel", "Seweryn", "Urszula"],
        ["Bystroń", "Czartowicz", "Falkiewicz", "Karpiel", "Narewska", "Wolański"], false),
    infamy: 0,
    city: "Warsaw",

    provinces: &[
        province("masovia", "Warsaw and Masovia", 133, 204, 62, 0, false, [210, 522], &[Services, Electronics, Pharma, Consumer],
            &["POL-3148"]),
        province("silesia", "Upper Silesia", 125, 132, 64, 2, false, [190, 503], &[Coal, Steel, Vehicles, Machinery],
            &["POL-3146"]),
        province("greater_poland", "Greater Poland", 87, 93, 60, 0, false, [169, 524], &[Machinery, Grain, Consumer, Vehicles],
            &["POL-3144"]),
        province("lower_silesia", "Lower Silesia and Opole", 104, 101, 60, 0, false, [170, 511], &[Metals, Machinery, Electronics, Chemicals],
            &["POL-3141", "POL-3167"]),
        province("lesser_poland", "Lesser Poland", 84, 75, 56, 0, false, [199, 501], &[Steel, Services, Chemicals],
            &["POL-3170"]),
        province("lodz", "Łódź", 69, 62, 56, 1, false, [195, 518], &[Consumer, Coal],
            &["POL-3147"]),
        province("pomerania", "Gdańsk and Pomerania", 57, 56, 60, 0, true, [186, 544], &[Machinery, Oil, Services],
            &["POL-3140"]),
        province("west_pomerania", "Szczecin and Lubusz", 71, 67, 58, 0, true, [146, 534], &[Machinery, Chemicals, Consumer],
            &["POL-3142", "POL-3143"]),
        province("kuyavia", "Kuyavia and the Lower Vistula", 54, 48, 56, 0, false, [180, 531], &[Chemicals, Grain, Machinery],
            &["POL-3145"]),
        province("lublin", "Lublin", 58, 42, 48, 1, false, [226, 512], &[Grain, Coal, Chemicals],
            &["POL-3151"]),
        province("subcarpathia", "Subcarpathia", 55, 40, 50, 0, false, [220, 500], &[Machinery, Arms, Gas],
            &["POL-3152"]),
        province("lakes", "The Masurian Lakes and Podlachia", 69, 53, 48, 1, false, [222, 535], &[Grain, Consumer],
            &["POL-3139", "POL-3150"]),
        province("holy_cross", "The Holy Cross Hills", 34, 27, 50, 0, false, [206, 509], &[Metals, Arms, Grain],
            &["POL-3149"]),
    ],
    brief: PowerBrief {
        challenge: 1,
        appeal: "One of NATO's newest members, on the way into the European Union with a growing economy and a divided cabinet.",
        problems: [
            "A coalition close to collapse",
            "Unprofitable mines and small farms",
            "An opposing president with a veto",
        ],
        plan: [
            "Keep the liberals in the cabinet if you can",
            "Use the talks with Brussels to guide reform",
            "Build influence in Central Europe",
        ],
    },
};
