//! Canada on 1 January 2000: a third-year majority over four opposition parties, a bill
//! about referendums before the Commons, a Senate nobody votes for, one customer for most
//! of what is sold, and a territory in the north that is nine months old. Sources are in
//! `docs/playable-countries.md`; numbers that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "CAN",
    home: "north_america",
    template: "GBR",
    facts: PowerFacts {
        name: "Canada",
        capital: "Ottawa",
        regime: "parliamentary",
        executive: "Jean Chrétien",
        office: "Prime Minister",
        currency: "CAD",
        population: 30_685_730,
        gdp: 744_773,
        gdp_published: "744773415931.587",
        tax: 28, services: 9, welfare: 4,
        energy: 132, food: 136, capacity: 92, approval: 50,
        at: [-100, 56],
        territorial_form: "federation",
    },
    parties: &[
        KitParty {
            profile: profile("CAN:liberal", 0, -25, 395),
            name: "Liberal Party", leader: "Jean Chrétien",
            ideology: "liberalism", seats: 53,
            speaks_for: &[Who::Professionals, Who::CivilService],
            wants: Some([(3, 24, 32), (4, 7, 12), (3, 3, 6)]),
        },
        KitParty {
            profile: profile("CAN:reform", 50, 40, 190),
            name: "Reform Party", leader: "Preston Manning",
            ideology: "national_conservatism", seats: 19,
            speaks_for: &[Who::Farmers, Who::Business],
            wants: Some([(4, 16, 26), (2, 5, 9), (2, 2, 4)]),
        },
        KitParty {
            profile: profile("CAN:bq", -25, -20, 105),
            name: "Bloc Québécois", leader: "Gilles Duceppe",
            ideology: "social_democracy", seats: 15,
            speaks_for: &[Who::Labour, Who::Civic],
            wants: Some([(2, 24, 34), (3, 7, 12), (3, 3, 7)]),
        },
        KitParty {
            profile: profile("CAN:ndp", -55, -40, 105),
            name: "New Democratic Party", leader: "Alexa McDonough",
            ideology: "democratic_socialism", seats: 7,
            speaks_for: &[Who::Labour, Who::Civic],
            wants: Some([(2, 26, 38), (4, 9, 14), (4, 4, 8)]),
        },
        KitParty {
            profile: profile("CAN:pc", 25, 5, 160),
            name: "Progressive Conservative Party", leader: "Joe Clark",
            ideology: "conservatism", seats: 6,
            speaks_for: &[Who::Business, Who::Professionals],
            wants: Some([(4, 18, 28), (3, 6, 10), (2, 2, 5)]),
        },
    ],
    suspended: &[],
    coalition: &["CAN:liberal"],
    profile: KitNation {
        color: [188, 126, 74],
        army: 15, navy: 20, air: 20, envoys: 4, prestige: 52, assertiveness: 6,
        neighbours: &["USA"],
        trait_name: "A Trusted Middle Power",
        trait_text: "A good reputation opens doors in almost every capital.",
        trait_effects: &[(E::EnvoyEffect, 14), (E::InfluenceGain, 8)],
    },
    relations: &[
        ("BRA", 12, &[]), ("CHN", 14, &[]), ("CUB", 18, &[]),
        ("DEU", 48, &[Pact::Alliance]), ("FRA", 44, &[Pact::Alliance]),
        ("GBR", 66, &[Pact::Alliance]), ("IND", 10, &[]), ("IRN", -10, &[]),
        ("JPN", 38, &[]), ("MMR", -24, &[]), ("PRK", -26, &[]), ("RUS", 14, &[]),
        ("SAU", 14, &[]), ("USA", 64, &[Pact::Alliance, Pact::Trade]), ("ZAF", 34, &[]),
        ("ITA", 46, &[Pact::Alliance]), ("TUR", 37, &[Pact::Alliance]), ("PAK", 8, &[]),
        ("KOR", 32, &[]),
        ("POL", 42, &[Pact::Alliance]), ("UKR", 36, &[]), ("FIN", 34, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "Settle the Quebec Question", icon: "question",
            text: "Agree clear rules for any future referendum and strengthen national unity.",
            effects: &[(E::Administration, 4, None), (E::Approval, 4, None)],
        },
        KitAgenda {
            name: "Peace and Disarmament", icon: "dove",
            text: "Build on the landmine treaty signed in Ottawa and on a long record of peacekeeping.",
            effects: &[(E::Prestige, 8, None), (E::InfluenceGain, 6, None)],
        },
        KitAgenda {
            name: "Develop the North", icon: "compass",
            text: "Improve transport and services in an Arctic region with very few inhabitants.",
            effects: &[(E::Income, 10, None), (E::Production, 1, None)],
        },
    ],
    leanings: &[
        ("JAM", 16), ("TTO", 14), ("HTI", 14), ("BHS", 12), ("GUY", 12), ("BLZ", 10), ("GHA", 8),
        ("TZA", 8), ("BIH", 8), ("ISL", 8), ("NOR", 6), ("CHL", 8), ("MEX", 6),
    ],

    politics: Opening {
        country: "CAN",
        power: [24, 13, 8, 19, 5, 14, 4, 13],
        coalition: &[Who::Business, Who::Professionals, Who::CivilService],
        laws: [
            S::OpenBallot, S::FreePress, S::CommunityPolicing, S::VolunteerArmy, S::SocialMarket,
            S::OpenTrade, S::ProgressiveTax, S::FreeUnions, S::SocialInsurance,
            S::NationalSchools, S::SkilledEntry, S::ExtractFirst,
        ],
        unrest: 7, grievances: 3, loyalty: 60, succession: 80,
        groups: [
            "The Street of Banks", "Car Plants and Sawmills", "The Grain Pool", "Bench, Bar and Campus",
            "Headquarters on the Canal", "The Mandarins", "Parish and Prairie Chapel", "Band Councils and Greens",
        ],
        given: ["Margot", "Duncan", "Solange", "Wendell", "Thérèse", "Lorne", "Anik", "Fergus"],
        family: ["Beauchesne", "MacAskill", "Kowalchuk", "Dufault", "Penner", "Tootalik", "Ransome", "Lachapelle"],
    },
    modern_laws: [
        S::ConstitutionalCourt, S::NationalHealth, S::PrivateEnergy, S::IndependentBank, S::DataRights,
        S::OpenDonations, S::LandMarket, S::EqualRights, S::FederalStates, S::PensionAccounts,
    ],
    society: social("CAN", [18, 4, 22, 16, 8, 14, 6, 8, 2, 2], [20, 22], 66),
    names: Names {
        country: "CAN",
        given: ["Maëlle", "Angus", "Rosalie", "Tavish", "Noémie", "Clifford", "Sheila", "Bastien", "Leora", "Gordie"],
        family: ["Archambault", "Birdsell", "Charbonneau", "Drummond", "Ferland", "Gillis", "Hrynyshyn", "Kablutsiak", "Laliberté", "McIsaac"],
    },
    regions: &[
        part("The Atlantic Provinces", 8, -10, 5, &[("CAN:pc", 90), ("CAN:ndp", 80), ("CAN:reform", -60), ("CAN:bq", -99)]),
        part("Quebec", 24, -15, -15, &[("CAN:bq", 300), ("CAN:reform", -97), ("CAN:ndp", -80), ("CAN:pc", 15)]),
        part("Ontario", 38, 10, 0, &[("CAN:liberal", 25), ("CAN:bq", -99), ("CAN:pc", 10)]),
        part("The Prairies", 17, 25, 20, &[("CAN:reform", 120), ("CAN:liberal", -40), ("CAN:bq", -99), ("CAN:ndp", 30)]),
        part("British Columbia and the North", 13, 10, -5, &[("CAN:reform", 125), ("CAN:liberal", -25), ("CAN:bq", -99), ("CAN:ndp", 65), ("CAN:pc", -60)]),
    ],
    terms: &[
        term(ElectedOffice::Lower, (2002, 6, 2), 5, 100),
        term(ElectedOffice::Regional, (2003, 10, 2), 4, 100),
    ],
    houses: &[
        house(ChamberKind::Lower, "House of Commons", 301, ChamberPower::Equal, 1, &[]),
        // Appointed to the age of seventy-five: no term in the calendar, so never elected.
        house(ChamberKind::Upper, "Senate of Canada", 105, ChamberPower::Delay, 10,
            &[("CAN:liberal", 50), ("CAN:pc", 40)]),
    ],
    ballot: BallotSystem::FirstPastThePost,
    threshold: 0,
    turnout: 67,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "CAN", crews: 3, openness: 100, growth: 20, science: 66,
        levels: [6, 9, 2, 6, 8, 7, 5, 6, 13, 5, 3, 9, 10, 1], deposits: [22, 18, 8, 24],
        needs: [180, 170, 40, 35, 110, 110, 90, 230, 300, 250, 110, 480, 330, 50],
        techs: &["precision_engineering", "microelectronics", "packet_networks", "combined_cycle",
            "modern_pharmacology", "trunk_routes", "high_yield_seeds", "mass_schooling", "open_universities",
            "sounding_rockets", "satellite_imaging", "combined_arms", "radar_networks", "signals_intelligence"],
        taste: &[Gas, Metals, Grain, Services],
    },
    character: character_of("CAN", &[TechBranch::Energy, TechBranch::Computing, TechBranch::Medicine],
        &[ResearchFocus::Universities, ResearchFocus::StartupTowns],
        &["tight_rock_drilling", "machine_learning", "genome_mapping"],
        &["power_spine", "science_city", "supercomputer"]),
    habits: ResearchHabits { carriers: false, fast_trains: false, engineered_crops: true, new_reactors: true },
    credit: credit_of("CAN", 89, CreditSource::GeneralGovernment, 25, 15, 310, 80, 270, BankMandate::Independent),
    currency: currency_of("CAN", CurrencyRegime::Float, CurrencySource::Authored, false, 420, CurrencySource::WorldBank),
    former_need: 40,
    sells_energy: true,

    forces: KitForces {
        officers: Officers {
            given: ["Alistair", "Brigitte", "Colm", "Denise", "Étienne", "Heather", "Murray", "Sylvie"],
            family: ["Aucoin", "Bouchard-Lane", "Cardinal", "Desrosiers", "Eccles", "Fairweather", "Gauthier", "Hollett",
                "Isbister", "Kerr", "Morneau", "Sinclair"],
            family_first: false,
        },
        army: &[(FormationKind::Infantry, 70), (FormationKind::Special, 30)],
        navy: &[(FormationKind::Escort, 80), (FormationKind::Submarine, 20)],
        air: &[(FormationKind::Fighter, 100)],
        doctrine: Some(Doctrine::Manoeuvre), steps: 1,
        borders: &[],
        fronts: &[("USA", Terrain::Plains, "The forty-ninth parallel")],
        winter: true,
    },
    nuclear: KitNuclear { force: None, civil: 68, treaty: true, test_ban: AccordStage::Member, sheltered: true },

    interests: &[
        interest("CAN", InterestKind::Lifeline, 3, "The American market", "More than four fifths of Canadian exports go to the United States.", &["USA"]),
        interest("CAN", InterestKind::Partner, 3, "The Atlantic guarantee", "Joint air defence with Washington and fifty years of membership in NATO.", &["USA", "GBR", "DEU", "ITA", "TUR", "POL"]),
        interest("CAN", InterestKind::Partner, 2, "Britain and France", "Close historical ties to both countries and membership of the Commonwealth and La Francophonie.", &["GBR", "FRA"]),
        interest("CAN", InterestKind::SecurityZone, 1, "The Arctic", "Canada shares the polar region with Russia, Iceland and Norway.", &["RUS", "ISL", "NOR"]),
        interest("CAN", InterestKind::Ambition, 2, "The Caribbean", "Trade, aid, banking and tourism link Canada with the islands.", &["HTI", "JAM", "TTO", "BHS", "GUY"]),
        interest("CAN", InterestKind::Ambition, 1, "Peacekeeping missions", "Canadian troops have helped to monitor ceasefires in several conflicts.", &["BIH", "RWA", "ETH"]),
        interest("CAN", InterestKind::Ambition, 1, "Pacific trade", "New markets for timber, wheat and potash beyond the United States.", &["JPN", "CHN", "CHL"]),
    ],
    stakes: &[
        (FlashpointId::Balkans, stake_of("CAN", None, 1)),
        (FlashpointId::GreatLakes, stake_of("CAN", None, 1)),
    ],
    ties: &[
        ("PRK", Ties::Severed, "No diplomatic relations yet; the two governments open them in February 2001."),
        ("USA", Ties::Mission, "The longest border, the largest trade and shared air defence."),
        ("GBR", Ties::Mission, "High commissions, a shared monarch and a long tradition of consultation."),
    ],
    envoys: (["Marguerite", "Ewan", "Odile", "Russell", "Priscille", "Hugh"],
        ["Chisholm", "Langevin", "Okpik", "Robitaille", "Strand", "Whitford"], false),
    infamy: 0,
    city: "Ottawa",

    provinces: &[
        province("newfoundland", "Newfoundland", 17, 13, 52, 2, true, [-570, 490], &[Oil, Metals, Grain],
            &["CAN-686"]),
        province("maritimes", "Nova Scotia and Prince Edward Island", 35, 26, 60, 0, true, [-630, 450], &[Gas, Grain, Services],
            &["CAN-685", "CAN-687"]),
        province("new_brunswick", "New Brunswick", 24, 19, 60, 1, true, [-664, 466], &[Oil, Consumer],
            &["CAN-684"]),
        province("quebec", "Quebec", 240, 209, 70, 9, true, [-720, 480], &[Metals, Machinery, Pharma, Consumer],
            &["CAN-683"]),
        province("ontario", "Ontario", 381, 409, 78, 0, true, [-800, 446], &[Vehicles, Services, Steel, Electronics, Machinery],
            &["CAN-682"]),
        province("manitoba", "Manitoba", 37, 32, 62, 2, true, [-976, 508], &[Grain, Metals, Machinery],
            &["CAN-630"]),
        province("saskatchewan", "Saskatchewan", 33, 31, 58, 2, false, [-1058, 524], &[Grain, Metals, Oil],
            &["CAN-631"]),
        province("alberta", "Alberta", 98, 133, 72, 2, false, [-1141, 528], &[Oil, Gas, Chemicals, Grain],
            &["CAN-632"]),
        province("british_columbia", "British Columbia", 132, 123, 68, 2, true, [-1226, 508], &[Consumer, Gas, Coal, Services],
            &["CAN-633"]),
        province("yukon_nwt", "Yukon and the Northwest Territories", 2, 4, 28, 1, false, [-1200, 640], &[Metals, Gas],
            &["CAN-636", "CAN-635"]),
        province("nunavut", "Nunavut", 1, 1, 16, 1, true, [-850, 660], &[Metals],
            &["CAN-634"]),
    ],
    brief: PowerBrief {
        challenge: 1,
        appeal: "A vast, wealthy country with one powerful neighbour and an unresolved question over the status of Quebec.",
        problems: [
            "Quebec came within a point of leaving",
            "Five sixths of your exports go to one country",
            "High debt, a small army and an empty north",
        ],
        plan: [
            "Settle the rules for any new referendum",
            "Reduce debt and find new export markets",
            "Support peacekeeping and develop the north",
        ],
    },
};
