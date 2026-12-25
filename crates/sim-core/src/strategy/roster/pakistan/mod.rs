//! Pakistan on 1 January 2000: a military government since 12 October 1999, the
//! constitution in abeyance and the assemblies suspended, sanctions after the nuclear
//! tests of 1998, a debt of about sixty percent of output and a line of control that was
//! fought over the summer before. Sources are in `docs/playable-countries.md`; numbers
//! that measure play are authored.
use super::*;
use EffectKind as E;
use Good::*;
use GroupKind as Who;
use Statute as S;

#[rustfmt::skip]
pub(super) static KIT: PowerKit = PowerKit {
    code: "PAK",
    home: "south_asia",
    template: "MMR",
    facts: PowerFacts {
        name: "Pakistan",
        capital: "Islamabad",
        regime: "military",
        executive: "Pervez Musharraf",
        office: "Chief Executive",
        currency: "PKR",
        population: 154_879_127,
        gdp: 99_484,
        gdp_published: "99484802344.5277",
        tax: 20, services: 5, welfare: 2,
        energy: 84, food: 101, capacity: 52, approval: 54,
        at: [73, 34],
        territorial_form: "delegated_unitary",
    },
    parties: &[KitParty {
        profile: profile("PAK:nsc", 10, 25, 700),
        name: "National Security Council", leader: "Pervez Musharraf",
        ideology: "military_nationalism", seats: 100,
        speaks_for: &[Who::Security, Who::CivilService],
        wants: None,
    }],
    suspended: &[
        ("Pakistan Muslim League (N)", (35, 40)),
        ("Pakistan Peoples Party", (-30, -15)),
        ("Muttahida Qaumi Movement", (10, -25)),
        ("Awami National Party", (-20, -20)),
    ],
    coalition: &["PAK:nsc"],
    profile: KitNation {
        color: [58, 116, 88],
        army: 64, navy: 9, air: 26, envoys: 3, prestige: 24, assertiveness: 38,
        neighbours: &["IND", "CHN", "IRN"],
        trait_name: "A Dominant Military",
        trait_text: "The army is the strongest institution in the country and shapes most decisions of state.",
        trait_effects: &[(E::Combat, 8), (E::Procurement, 10)],
    },
    relations: &[
        ("BRA", 2, &[]), ("CHN", 62, &[Pact::Nonaggression, Pact::Trade]), ("CUB", 6, &[]),
        ("DEU", 14, &[]), ("FRA", 10, &[]), ("GBR", 18, &[]),
        ("IND", -52, &[]), ("IRN", 10, &[]), ("JPN", 14, &[]),
        ("MMR", 14, &[]), ("PRK", 24, &[]), ("RUS", -16, &[]),
        ("SAU", 52, &[Pact::Trade]), ("USA", 8, &[]), ("ZAF", 8, &[]),
        ("ITA", 14, &[]), ("TUR", 44, &[]),
    ],
    agendas: [
        KitAgenda {
            name: "The Seven-Point Agenda", icon: "television",
            text: "Carry out the general's programme of economic recovery and accountable government.",
            effects: &[(E::Administration, 5, None), (E::Approval, 5, None)],
        },
        KitAgenda {
            name: "Alliance with China", icon: "mountains",
            text: "Rely on close and lasting ties with Beijing for arms, roads and investment.",
            effects: &[(E::Opinion, 12, Some("CHN")), (E::Army, 8, None)],
        },
        KitAgenda {
            name: "Water for Every Province", icon: "drop",
            text: "Share and conserve the Indus, on which a hundred and fifty million people depend.",
            effects: &[(E::FoodCapacity, 6, None), (E::EnergyCapacity, 6, None)],
        },
    ],
    leanings: &[
        ("AFG", 34), ("BGD", 6), ("LKA", 10), ("NPL", 6), ("TJK", 4), ("TKM", 4), ("ARE", 6), ("MDV", 6),
    ],

    politics: Opening {
        country: "PAK",
        power: [12, 6, 20, 7, 28, 10, 13, 4],
        coalition: &[Who::Security, Who::CivilService],
        laws: [
            S::NoBallot, S::FreePress, S::Gendarmerie, S::PoliticalArmy, S::GuidedMarket,
            S::ProtectedMarkets, S::ConsumptionTax, S::OfficialUnions, S::FamilyCare,
            S::BasicSchools, S::ClosedBorders, S::EnergyIndependence,
        ],
        unrest: 22, grievances: 10, loyalty: 62, succession: 40,
        groups: [
            "Mill Owners and Traders", "Railway and Textile Unions", "Canal Landlords", "Bar Associations",
            "The Corps Commanders", "District Management", "Seminaries and Shrines", "Rights Commissions",
        ],
        given: ["Adeel", "Bushra", "Faisal", "Nasreen", "Salman", "Rubina", "Tariq", "Zohra"],
        family: ["Khattana", "Lodhi", "Marwat", "Qazalbash", "Rajar", "Soomarani", "Tiwana", "Wattoo"],
    },
    modern_laws: [
        S::LoyalCourts, S::OutOfPocket, S::StateMonopoly, S::TreasuryBank, S::BulkCollection,
        S::WatchdogAgency, S::GreatEstates, S::TraditionalFamily, S::AppointedGovernors, S::OldAgeAtHome,
    ],
    society: social("PAK", [14, 44, 6, 4, 8, 6, 3, 2, 3, 10], [70, 20], 27),
    names: Names {
        country: "PAK",
        given: ["Ayesha", "Babar", "Dur-e-Shahwar", "Ejaz", "Farida", "Gul", "Hamid", "Kulsoom", "Mahnoor", "Yasir"],
        family: ["Afridi", "Bangash", "Chandio", "Durrani", "Gillani", "Janjua", "Kakar", "Memon", "Pirzada", "Zardozi"],
    },
    regions: &[
        part("Northern Punjab", 22, 10, 20, &[]),
        part("Central and Southern Punjab", 34, 0, 25, &[]),
        part("Karachi and Hyderabad", 11, 5, -25, &[]),
        part("Rural Sindh", 13, -25, 10, &[]),
        part("The Frontier", 15, -10, 40, &[]),
        part("Balochistan", 5, -20, 20, &[]),
    ],
    terms: &[
        term(ElectedOffice::Circle, (2001, 10, 7), 3, 100),
        // The army has suspended the assemblies and named no day for a vote.
        term(ElectedOffice::Lower, NO_DATE, 5, 100),
        term(ElectedOffice::Presidency, NO_DATE, 5, 100),
    ],
    houses: &[],
    ballot: BallotSystem::FirstPastThePost,
    threshold: 0,
    turnout: 42,

    industry: IndustryProfile {
        // Order: oil gas coal metals grain chem steel mach vehi elec med cons soft arms
        id: "PAK", crews: 2, openness: 88, growth: 32, science: 18,
        levels: [2, 7, 1, 1, 34, 4, 2, 3, 2, 1, 2, 26, 1, 4], deposits: [2, 9, 6, 8],
        needs: [180, 160, 25, 25, 1080, 130, 90, 150, 90, 80, 80, 520, 40, 190],
        techs: &["precision_engineering", "guided_weapons", "trunk_routes", "high_yield_seeds",
            "mass_schooling", "combined_arms", "signals_intelligence", "modern_pharmacology"],
        taste: &[Consumer, Grain, Arms, Gas],
    },
    character: character_of("PAK", &[TechBranch::Food, TechBranch::Strategic, TechBranch::Land],
        &[ResearchFocus::DefenceLaboratories, ResearchFocus::BorrowAndImprove],
        &["drip_irrigation", "unmanned_aircraft", "cheap_solar"],
        &["great_port", "power_spine", "seed_vault"]),
    habits: ResearchHabits { carriers: false, fast_trains: false, engineered_crops: true, new_reactors: true },
    credit: credit_of("PAK", 61, CreditSource::CentralGovernment, 50, 95, 330, 36, 440, BankMandate::Controlled),
    currency: currency_of("PAK", CurrencyRegime::Managed, CurrencySource::Authored, true, 340, CurrencySource::WorldBank),
    former_need: 8,
    sells_energy: false,

    forces: KitForces {
        officers: Officers {
            given: ["Asad", "Bilal", "Daniyal", "Haroon", "Imtiaz", "Nadia", "Sarfraz", "Usman"],
            family: ["Awan", "Bhatti", "Cheema", "Gondal", "Hashmi", "Jadoon", "Kiyani", "Malik",
                "Noon", "Rana", "Satti", "Warraich"],
            family_first: false,
        },
        army: &[(FormationKind::Infantry, 55), (FormationKind::Armoured, 30), (FormationKind::Special, 15)],
        navy: &[(FormationKind::Submarine, 100)],
        air: &[(FormationKind::Fighter, 100)],
        doctrine: Some(Doctrine::Firepower), steps: 1,
        borders: &["AFG"],
        fronts: &[
            ("IND", Terrain::Plains, "The Punjab front"),
            ("CHN", Terrain::Mountains, "The Karakoram front"),
            ("IRN", Terrain::Desert, "The Makran front"),
        ],
        winter: false,
    },
    nuclear: KitNuclear { force: Some(([2, 0, 2], 8)), civil: 40, treaty: false, test_ban: AccordStage::Outside, sheltered: false },

    interests: &[
        interest("PAK", InterestKind::Rival, 3, "New Delhi", "Three wars, a disputed border in Kashmir and nuclear tests on both sides in 1998.", &["IND"]),
        interest("PAK", InterestKind::SecurityZone, 3, "The western passes", "The generals want a friendly government in Afghanistan.", &["AFG"]),
        interest("PAK", InterestKind::Partner, 3, "Partnership with China", "China has supplied roads, a reactor and much of the army's equipment.", &["CHN"]),
        interest("PAK", InterestKind::Partner, 2, "Riyadh", "Saudi Arabia provides oil on easy terms and loans in difficult years.", &["SAU"]),
        interest("PAK", InterestKind::Partner, 1, "Strained Western ties", "Relations suffered when Washington withheld aircraft that had already been paid for.", &["USA", "GBR"]),
        interest("PAK", InterestKind::Lifeline, 2, "Oil and wages from the Gulf", "Tankers bring oil, and millions of workers send money home.", &["ARE", "KWT", "OMN"]),
        interest("PAK", InterestKind::Ambition, 1, "Trade with Central Asia", "Pakistan could offer landlocked states a route to the sea.", &["TJK", "TKM", "UZB", "KGZ"]),
    ],
    stakes: &[
        (FlashpointId::Kashmir, stake_of("PAK", Some(1), 3)),
        (FlashpointId::Gulf, stake_of("PAK", None, 1)),
    ],
    ties: &[
        ("IND", Ties::Mission, "High commissions on both sides, under constant surveillance."),
    ],
    envoys: (["Afsheen", "Hyder", "Mehreen", "Riaz", "Shaista", "Waqar"],
        ["Burki", "Hamdani", "Naqvi", "Rizwani", "Sikander", "Yusufi"], false),
    infamy: 12,
    city: "Islamabad",

    provinces: &[
        province("punjab", "Punjab", 541, 560, 50, 2, false, [724, 312], &[Consumer, Grain, Machinery, Chemicals],
            &["PAK-1113"]),
        province("sindh", "Sindh", 223, 292, 48, 6, true, [686, 262], &[Oil, Services, Steel, Consumer],
            &["PAK-1114"]),
        province("frontier", "North-West Frontier", 130, 88, 38, 4, false, [718, 343], &[Grain, Consumer, Arms],
            &["PAK-1123"]),
        province("tribal", "The Tribal Areas", 23, 6, 16, 14, false, [701, 330], &[Grain],
            &["PAK-1112"]),
        province("balochistan", "Balochistan", 48, 32, 24, 10, true, [660, 284], &[Gas, Metals, Coal],
            &["PAK-1108"]),
        province("islamabad", "Islamabad", 6, 13, 66, 0, false, [731, 337], &[Services, Electronics],
            &["PAK-1110"]),
        province("azad_kashmir", "Azad Kashmir", 22, 7, 34, 3, false, [738, 339], &[Grain],
            &["PAK-1109"]),
        province("northern_areas", "The Northern Areas", 7, 2, 22, 2, false, [748, 358], &[Metals],
            &["PAK-1111"]),
    ],
    brief: PowerBrief {
        challenge: 3,
        appeal: "A nuclear power under military rule, with a great river, heavy debts and a disputed border with India.",
        problems: [
            "A nuclear rival next door",
            "Heavy debts and few willing lenders",
            "No parliament, and pressure to restore it",
        ],
        plan: [
            "Prevent escalation in Kashmir",
            "Ask Beijing and Riyadh for support",
            "Decide when to return to civilian rule",
        ],
    },
};
