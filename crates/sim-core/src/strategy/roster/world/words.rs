//! Words for countries that have no author yet: traits, agendas, groups and briefings,
//! chosen by situation. They are written to fit any country in the same position.
use super::*;
use EffectKind as E;

/// What shapes the first years of a government more than anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::strategy) enum WorldSituation {
    /// A state that fights for its own existence.
    Broken,
    OilState,
    /// Out of the Soviet Union or its circle nine years ago.
    AfterPlan,
    RichAndCalm,
    Island,
    Inland,
    Young,
    Middle,
}
pub(super) fn situation(land: &Land) -> WorldSituation {
    let planned = member("cis", land.code)
        || [
            "EST", "LVA", "LTU", "CZE", "SVK", "HUN", "ROU", "BGR", "ALB", "SRB", "HRV", "SVN",
            "BIH", "MKD", "MNG",
        ]
        .contains(&land.code);
    if land.tension >= 3 {
        WorldSituation::Broken
    } else if economy::oil(land) >= 9 && land.wealth < 3
        || member("gcc", land.code)
        || land.code == "BRN"
    {
        WorldSituation::OilState
    } else if planned {
        WorldSituation::AfterPlan
    } else if land.wealth == 3 {
        WorldSituation::RichAndCalm
    } else if land.near.is_empty() || land.people < 2_000_000 && land.coast() {
        WorldSituation::Island
    } else if !land.coast() {
        WorldSituation::Inland
    } else if land.wealth == 0 {
        WorldSituation::Young
    } else {
        WorldSituation::Middle
    }
}
type Trait = (&'static str, &'static str, &'static [(EffectKind, i32)]);
pub(super) fn character(land: &Land) -> Trait {
    match situation(land) {
        WorldSituation::Broken => (
            "Wartime Society",
            "Years of conflict have left experienced fighters and a damaged economy.",
            &[(E::Combat, 6), (E::Income, -4)],
        ),
        WorldSituation::OilState => (
            "Oil Economy",
            "Oil and gas exports provide most public revenue, while other industries remain small.",
            &[(E::Income, 8), (E::Production, -1)],
        ),
        WorldSituation::AfterPlan => (
            "Post-Communist Transition",
            "A well-trained workforce adapts to new owners, markets and institutions.",
            &[(E::Research, 2), (E::Income, 2)],
        ),
        WorldSituation::RichAndCalm => (
            "Strong Institutions",
            "Reliable public administration and high incomes support stable government.",
            &[(E::EnvoyEffect, 8), (E::Income, 3)],
        ),
        WorldSituation::Island => (
            "Island Economy",
            "Trade depends on shipping, tourism and fisheries.",
            &[(E::EnvoyEffect, 6), (E::InfluenceGain, 6)],
        ),
        WorldSituation::Inland => (
            "Landlocked Economy",
            "Imports and exports pass through neighbouring countries at additional cost.",
            &[(E::EnvoyEffect, 6), (E::PublicMood, 1)],
        ),
        WorldSituation::Young => (
            "Young Population",
            "A large share of the population is of school age and public services are limited.",
            &[(E::PublicMood, 1), (E::Income, 3)],
        ),
        WorldSituation::Middle => (
            "Growing Middle Class",
            "Urban growth raises incomes and the demand for public services.",
            &[(E::Income, 5), (E::Production, 1)],
        ),
    }
}
fn agenda(
    name: &'static str,
    icon: &'static str,
    text: &'static str,
    effects: &'static [(EffectKind, i32, Option<&'static str>)],
) -> KitAgenda {
    KitAgenda {
        name,
        icon,
        text,
        effects,
    }
}
/// Three steps that every country in the same situation has to take in some form.
pub(super) fn agendas(land: &Land) -> [KitAgenda; 3] {
    let near = land.region;
    let first = match situation(land) {
        WorldSituation::Broken => agenda(
            "Security on Main Roads",
            "path",
            "Regular patrols replace armed checkpoints on the main routes from the capital.",
            &[(E::Administration, 5, None), (E::Approval, 5, None)],
        ),
        WorldSituation::OilState => agenda(
            "Stabilisation Fund",
            "vault",
            "Part of the oil revenue is saved for years of low prices.",
            &[(E::Cash, 50, None), (E::Administration, 3, None)],
        ),
        WorldSituation::AfterPlan => agenda(
            "Company and Property Register",
            "factory",
            "Ownership of land and former state firms is recorded and legally protected.",
            &[(E::Income, 8, None), (E::Administration, 4, None)],
        ),
        WorldSituation::RichAndCalm => agenda(
            "Public Investment Plan",
            "house",
            "Hospitals, bridges and railways are renewed while public finances are sound.",
            &[(E::Administration, 4, None), (E::Income, 7, None)],
        ),
        WorldSituation::Island => agenda(
            "Port and Shipping Programme",
            "boat",
            "Improved port facilities and subsidised routes make supply more regular.",
            &[(E::Income, 9, None), (E::Approval, 3, None)],
        ),
        WorldSituation::Inland => agenda(
            "Transit Corridor Agreement",
            "path",
            "Agreements on roads and tariffs reduce the cost of reaching foreign ports.",
            &[(E::Income, 9, None), (E::Administration, 3, None)],
        ),
        WorldSituation::Young => agenda(
            "Teacher Training Programme",
            "graduation",
            "New colleges train primary teachers for rural districts.",
            &[(E::PublicMood, 2, None), (E::Approval, 4, None)],
        ),
        WorldSituation::Middle => agenda(
            "Municipal Infrastructure Fund",
            "path",
            "Paved streets, drainage and market halls in growing towns.",
            &[(E::Income, 8, None), (E::Approval, 4, None)],
        ),
    };
    let second = KitAgenda {
        name: "Good Neighbour Policy",
        icon: "handshake",
        text: "Regular ministerial meetings and joint projects with neighbouring states.",
        effects: hold(vec![
            (E::RegionInfluence, 5, Some(near)),
            (E::Prestige, 3, None),
        ]),
    };
    let third = match situation(land) {
        WorldSituation::Broken => agenda(
            "National Reconciliation",
            "peace",
            "Compensation, local courts and a public record of wartime abuses.",
            &[(E::PublicMood, 3, None), (E::Prestige, 5, None)],
        ),
        WorldSituation::OilState => agenda(
            "Non-Oil Industry Plan",
            "factory",
            "Investment in manufacturing, ports and technical education.",
            &[(E::Income, 14, None), (E::Research, 2, None)],
        ),
        _ => agenda(
            "National Export Strategy",
            "package",
            "Quality standards and marketing for the most competitive products.",
            &[(E::Income, 15, None), (E::Prestige, 3, None)],
        ),
    };
    [first, second, third]
}
/// Names of the eight interest groups, in `GroupKind::ALL` order.
pub(super) fn groups(land: &Land) -> [&'static str; 8] {
    let city = land.row.capital.as_str();
    let open = land.regime.competitive();
    let rich = land.wealth >= 2;
    [
        match land.pick(1, &["a", "b", "c"]) {
            _ if economy::oil(land) >= 9 => "Oil Industry Association",
            "a" => keep(format!("{city} Chamber of Commerce")),
            "b" => "Merchants' and Importers' League",
            _ => "Federation of Employers",
        },
        match (open, rich) {
            (true, true) => land.pick(2, &["Confederation of Trade Unions", "Joint Union Council"]),
            (true, false) => land.pick(2, &["Federation of Trade Unions", "Congress of Labour"]),
            _ => "State Trade Union Federation",
        },
        match land.region {
            "middle_east" | "north_africa" => "Farmers' and Herders' Union",
            "oceania" | "caribbean" => "Farmers' and Fishers' Association",
            "eurasia" => "Association of Agricultural Enterprises",
            _ if rich => "National Farmers' Union",
            _ => land.pick(3, &["Village Cooperatives", "Smallholders' Association"]),
        },
        land.pick(
            4,
            &[
                "Bar and Medical Associations",
                "Academic and Legal Associations",
                "Medical and Engineering Associations",
            ],
        ),
        match land.regime {
            Regime::Military => "Armed Forces Command",
            Regime::Personalist | Regime::SingleParty => "Security Directorate",
            Regime::AbsoluteMonarchy => "Royal Guard",
            _ => land.pick(5, &["General Staff", "Armed Forces and Veterans"]),
        },
        keep(format!("Central Administration in {city}")),
        faith(land),
        if open {
            land.pick(
                6,
                &[
                    "Citizens' Forum",
                    "Neighbourhood Associations",
                    "Human Rights and Press Associations",
                ],
            )
        } else {
            land.pick(
                6,
                &[
                    "Independent Journalists",
                    "Student and Exile Organisations",
                    "Underground Civic Groups",
                ],
            )
        },
    ]
}
fn faith(land: &Land) -> &'static str {
    if land.muslim() {
        return land.pick(7, &["Mosques and Endowments", "Council of Scholars"]);
    }
    if land.faith(&["orthodox"]) >= 45 {
        return "The Orthodox Church";
    }
    if land.faith(&["buddh"]) >= 45 {
        return "Buddhist Clergy";
    }
    if land.faith(&["hindu"]) >= 45 {
        return "Temple Trusts";
    }
    if land.faith(&["jew"]) >= 45 {
        return "Religious Councils";
    }
    if land.faith(&["catholic"]) >= 45 {
        return "The Bishops' Conference";
    }
    if land.faith(&["protestant", "lutheran", "christian", "anglican"]) >= 45 {
        return "Council of Churches";
    }
    "Religious Communities"
}
pub(super) fn brief(land: &Land) -> PowerBrief {
    let hard = land.tension + i32::from(land.wealth == 0) + i32::from(land.stat("debt_pct") > 100);
    let (appeal, first, plan) = match situation(land) {
        WorldSituation::Broken => (
            "A divided state whose authority has to be restored.",
            "Armed groups control parts of the country",
            "End the fighting before starting large reforms",
        ),
        WorldSituation::OilState => (
            "Large oil revenue and an economy that depends on it.",
            "Public revenue depends on one export",
            "Save in good years and develop other industries",
        ),
        WorldSituation::AfterPlan => (
            "An economy in transition from central planning to the market.",
            "Outdated industry and weak market rules",
            "Secure property rights, then open export markets",
        ),
        WorldSituation::RichAndCalm => (
            "A wealthy, stable country with influence through trade and diplomacy.",
            "An ageing population and rising pension costs",
            "Use economic strength and diplomacy to gain influence",
        ),
        WorldSituation::Island => (
            "A small island economy that depends on partners and sea trade.",
            "High transport costs and dependence on imports",
            "Secure trade partners and investment",
        ),
        WorldSituation::Inland => (
            "A landlocked country whose trade depends on its neighbours.",
            "No direct access to the sea",
            "Maintain good relations with transit countries",
        ),
        WorldSituation::Young => (
            "A young, poor country with great potential for growth.",
            "Too few schools, roads and clinics",
            "Invest in schools and farming before industry",
        ),
        WorldSituation::Middle => (
            "A middle-income country with a growing economy.",
            "Unequal incomes between regions",
            "Expand exports and extend public services",
        ),
    };
    let debt = land.stat("debt_pct");
    let prices = land.stat("inflation_bps");
    let second = if prices > 2500 {
        "High inflation reduces household incomes"
    } else if debt > 90 {
        "High public debt limits spending"
    } else if land.tension >= 2 {
        "Tension between the provinces and the capital"
    } else if land.stat("unemployed_permille") > 120 {
        "High unemployment"
    } else {
        "Limited influence on larger powers"
    };
    let third = match land.regime {
        Regime::Military => "The military government has no electoral mandate",
        Regime::Personalist => "Power depends on one leader and the succession is open",
        Regime::SingleParty => "One-party rule without open elections",
        Regime::AbsoluteMonarchy => "Royal rule with little public participation",
        Regime::Theocracy => "Diplomatic isolation",
        _ if land.stat("military_permille") < 12 => "Small armed forces with limited equipment",
        _ => "The government depends on its parliamentary majority",
    };
    PowerBrief {
        challenge: hard.clamp(0, 3) as u8,
        appeal,
        problems: [first, second, third],
        plan: [
            plan,
            match land.pick(8, &["a", "b"]) {
                "a" => "Seek a partnership with a larger power",
                _ => "Take part in regional organisations",
            },
            if land.regime.competitive() {
                "Show results before the next election"
            } else {
                "Decide how much political participation to allow"
            },
        ],
    }
}
