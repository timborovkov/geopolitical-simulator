//! Industry, money and debt of a country from its row.
use super::*;
use Good::*;

/// Thousandths of the smaller states' joint oil output.
pub(super) fn oil(land: &Land) -> i64 {
    leading_share(land.code, Oil)
}
pub(super) fn tax(land: &Land) -> i32 {
    // The table counts taxes of the central government; the game's rate covers the whole
    // state and, in poor countries, the grants of donors. The additions are estimates.
    let taken = land.stat("tax_permille") as i32 / 10;
    (taken + land.by_wealth([11, 8, 8, 6])).clamp(18, 36)
}
pub(super) fn energy(land: &Land) -> i32 {
    let dug: i64 = [Oil, Gas, Coal]
        .map(|g| leading_share(land.code, g))
        .iter()
        .sum();
    let per_dollar = dug * 9_000_000 / land.gdp / 1000;
    (80 + land.wealth as i32 * 4 + (per_dollar as i32).min(80)).clamp(60, 170)
}
pub(super) fn food(land: &Land) -> i32 {
    let farms = land.stat("farming_permille") as i32;
    let dry = matches!(land.region, "north_africa" | "middle_east");
    (72 + farms / 10 + if dry { -14 } else { 6 } - land.tension * 3).clamp(50, 140)
}
/// Levels are measured against the size of the economy: one level of a good yields
/// `PLANT_BPS` basis points of GDP times the size of its plants.
fn level(land: &Land, good: Good, billions_permille: i64) -> i32 {
    let plant = land.gdp * PLANT_BPS * i64::from(good.info().size) / 1_000_000;
    // Billions times a thousandth is a million, the unit of GDP.
    ((billions_permille + plant / 2) / plant.max(1)) as i32
}
pub(super) fn industry(land: &Land) -> IndustryProfile {
    let farms = land.stat("farming_permille") as i32 / 10;
    let factories = land.stat("factories_permille") as i32 / 10;
    let rents = land.stat("resource_rents_permille") as i32 / 10;
    let w = land.wealth as i32;
    let listed = |g: Good| {
        level(
            land,
            g,
            leading_share(land.code, g) * WORLD_NEEDS[g.index()],
        )
    };
    // What a country of this kind makes even when it is no leading producer.
    let plain = |g: Good| match g {
        Oil | Gas => 0,
        Coal => i32::from(rents >= 4 && w < 3),
        Metals => (rents / 4).clamp(1, 6),
        Grain => (4 + farms * 6 / 5).min(44),
        Chemicals => 1 + factories / 5,
        Steel => 1 + factories / 9,
        Machinery => 1 + factories * (w + 1) / 14,
        Vehicles => factories * w / 14,
        Electronics => factories * w / 16,
        Pharma => 1 + w,
        Consumer => 6 + factories * 4 / 5,
        Services => 1 + 2 * w,
        Arms => 1 + (land.stat("military_permille") as i32 / 40).min(3),
    };
    let levels = std::array::from_fn(|k| {
        let g = Good::ALL[k];
        listed(g).max(plain(g)).min(160)
    });
    let needs = std::array::from_fn(|k| match Good::ALL[k] {
        Arms => 30 + (land.stat("military_permille") as i32 * 3).min(260),
        g => NEEDS[land.wealth][g.index()],
    });
    let room = |g: Good| levels[g.index()] + 1 + levels[g.index()] / 3;
    let mut taste: Vec<Good> = Good::ALL.to_vec();
    taste.sort_by_key(|g| std::cmp::Reverse(levels[g.index()] * g.info().size));
    taste.truncate(4);
    IndustryProfile {
        id: land.code,
        crews: match land.gdp {
            ..60_000 => 1,
            60_000..400_000 => 2,
            _ => 3,
        },
        openness: land.by_wealth([86, 90, 94, 100]) - if land.regime.competitive() { 0 } else { 3 },
        growth: [42, 38, 30, 18][land.wealth],
        science: land.by_wealth([9, 18, 30, 60]),
        levels,
        deposits: [
            room(Oil) - i32::from(levels[0] == 0),
            room(Gas) - i32::from(levels[1] == 0),
            room(Coal),
            room(Metals) + rents / 2,
        ],
        needs,
        techs: match land.wealth {
            0 => &["high_yield_seeds", "combined_arms"],
            1 => &[
                "precision_engineering",
                "modern_pharmacology",
                "trunk_routes",
                "high_yield_seeds",
                "mass_schooling",
                "combined_arms",
            ],
            2 => &[
                "precision_engineering",
                "packet_networks",
                "modern_pharmacology",
                "combined_cycle",
                "trunk_routes",
                "high_yield_seeds",
                "mass_schooling",
                "combined_arms",
                "radar_networks",
            ],
            _ => &[
                "precision_engineering",
                "microelectronics",
                "packet_networks",
                "combined_cycle",
                "modern_pharmacology",
                "guided_weapons",
                "trunk_routes",
                "high_yield_seeds",
                "mass_schooling",
                "combined_arms",
                "radar_networks",
                "signals_intelligence",
            ],
        },
        taste: hold(taste),
    }
}
/// Needs outside industry by income group, in basis points of GDP, set between the
/// profiles written by hand for countries of the same group.
#[rustfmt::skip]
const NEEDS: [[i32; GOODS]; 4] = [
    // oil gas coal metals grain chem steel mach vehi elec med cons soft arms
    [180, 50, 15, 25, 1150, 80, 60, 120, 80, 60, 70, 500, 25, 0],
    [230, 80, 25, 35, 700, 110, 90, 180, 140, 120, 80, 540, 60, 0],
    [240, 80, 30, 45, 450, 130, 120, 240, 230, 200, 90, 540, 130, 0],
    [150, 60, 20, 20, 130, 110, 65, 240, 320, 250, 115, 480, 300, 0],
];
pub(super) fn character(land: &Land) -> Character {
    use ResearchFocus as F;
    use TechBranch as B;
    let (likes, goals): (&'static [B], &'static [&'static str]) = match land.wealth {
        _ if oil(land) >= 20 => (
            &[B::Energy, B::Food],
            &["deepwater_fields", "drip_irrigation", "cheap_solar"],
        ),
        3 => (
            &[B::Computing, B::Medicine, B::Industry],
            &["machine_learning", "gene_editing", "cheap_solar"],
        ),
        2 => (
            &[B::Industry, B::Computing],
            &["industrial_robotics", "cloud_platforms", "cheap_solar"],
        ),
        1 => (
            &[B::Industry, B::Food],
            &["cloud_platforms", "precision_farming", "cheap_solar"],
        ),
        _ => (
            &[B::Food, B::Society],
            &["mass_schooling", "trunk_routes", "drip_irrigation"],
        ),
    };
    let focus: &'static [F] = match land.wealth {
        3 => &[F::Universities, F::StartupTowns],
        2 => &[F::StateChampions, F::BorrowAndImprove],
        _ => &[F::BorrowAndImprove],
    };
    let projects: &'static [&'static str] = match (land.coast(), land.wealth) {
        (true, 3) => &["science_city", "great_port"],
        (true, _) => &["great_port", "seed_vault"],
        _ => &["power_spine", "seed_vault"],
    };
    character_of(land.code, likes, focus, goals, projects)
}
/// What the interest of the first year takes, in basis points of output.
pub(super) fn interest(land: &Land) -> i64 {
    let o = credit(land);
    let abroad = o.abroad.map_or(o.coupon, |a| a.interest);
    o.debt * (o.foreign * i64::from(abroad) + (100 - o.foreign) * i64::from(o.coupon)) / 10_000
}
/// Services a government pays for, in percent of output. Heavy interest leaves less.
pub(super) fn services(land: &Land) -> i32 {
    let usual = land.by_wealth([5, 6, 8, 10]);
    (usual - (interest(land) / 200) as i32).max(3)
}
pub(super) fn credit(land: &Land) -> CreditOpening {
    let row = land.debt();
    let debt = row.debt_pct;
    let source = match row.source.as_str() {
        "general" => CreditSource::GeneralGovernment,
        "central" => CreditSource::CentralGovernment,
        "outlook" => CreditSource::WorldEconomicOutlook,
        "bank" => CreditSource::WorldBank,
        "external" => CreditSource::ExternalOnly,
        _ => CreditSource::Authored,
    };
    // Little of what a poor country owes was ever lent at home. Above two fifths of its
    // output the rest is owed abroad, though the bank's list of loans does not show it.
    let home = |foreign: i64| {
        if land.wealth < 2 {
            (100 - foreign).min(4000 / debt.max(1))
        } else {
            100 - foreign
        }
    };
    let (foreign, abroad) = match (row.foreign_pct, row.interest_bps, row.repaid_bps) {
        (Some(listed), Some(interest), Some(repaid)) => {
            let foreign = 100 - home(listed);
            // What was paid was paid on the listed loans; nothing is known of the others.
            let over = |bps: i32| (i64::from(bps) * listed / foreign.max(1)) as i32;
            let terms = OldLoans {
                interest: over(interest),
                repaid: over(repaid),
            };
            (foreign, Some(terms))
        }
        // Nothing is published for these. Those with great debts were cut off from lenders
        // and paid little: an estimate.
        _ if land.wealth < 3 && debt > 90 => {
            let terms = OldLoans {
                interest: 60,
                repaid: 50,
            };
            (100 - (4000 / debt).min(80), Some(terms))
        }
        _ if land.wealth < 2 => {
            let terms = OldLoans {
                interest: 120,
                repaid: 300,
            };
            (100 - home(80), Some(terms))
        }
        _ => ([80, 65, 50, 35][land.wealth], None),
    };
    let euro = land.row.currency == "EUR";
    let trust = land.by_wealth([42, 48, 60, 84]) - (debt / 12).min(8) as i32 - land.tension * 4;
    let opening = credit_of(
        land.code,
        debt,
        source,
        foreign,
        if euro {
            0
        } else {
            [98, 92, 80, 30][land.wealth]
        },
        land.by_wealth([140, 280, 330, 285]),
        trust.clamp(12, 92),
        (land.stat("inflation_bps") as i32).clamp(-150, 20_000),
        match (land.regime.competitive(), land.wealth) {
            (true, 2 | 3) => BankMandate::Independent,
            (true, _) => BankMandate::Guided,
            _ => BankMandate::Controlled,
        },
    );
    CreditOpening { abroad, ..opening }
}
/// Money tied to another currency by treaty or law on 1 January 2000.
const PEGGED: &str = "XOF XAF KMF BAM BGN EEK LTL ARS PAB DJF AED BHD OMR QAR KWD JOD LBP BSD BZD \
    NAD LSL SZL BTN NPR BND MYR SYP IQD ANG CVE DKK LVL MTL";
pub(super) fn currency(land: &Land) -> CurrencyOpening {
    let code = land.row.currency.as_str();
    let (regime, source) = match code {
        "EUR" => (CurrencyRegime::Union, CurrencySource::Commission),
        _ if PEGGED.split_whitespace().any(|c| c == code) => {
            (CurrencyRegime::Peg, CurrencySource::Authored)
        }
        _ if land.wealth >= 2 && land.regime.competitive() => {
            (CurrencyRegime::Float, CurrencySource::Authored)
        }
        _ => (CurrencyRegime::Managed, CurrencySource::Authored),
    };
    let controls = !land.regime.competitive() && !member("gcc", land.code);
    let known = if land.published("reserves_bps") {
        CurrencySource::WorldBank
    } else {
        CurrencySource::Authored
    };
    let reserves = (land.stat("reserves_bps") as i32).clamp(50, 9000);
    currency_of(land.code, regime, source, controls, reserves, known)
}
/// Yearly output of all smaller states of the pack together in the year 2000, in
/// million US dollars: the sum of the World Bank figures the table and the kits use.
const SMALLER_STATES_GDP: i64 = 10_221_000;
pub(super) fn former_need(land: &Land) -> i64 {
    (land.gdp * 1000 + SMALLER_STATES_GDP / 2) / SMALLER_STATES_GDP
}
