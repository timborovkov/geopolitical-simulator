//! The plan of every country that has no plan of its own yet: one shared tree, a chapter
//! that fits the situation, and the three goals the country's own table asks for.
//!
//! Everything here is authored for the game. The words name no country, person or
//! company, because the same page is read in many capitals.
use super::short::*;
use crate::strategy::{WorldPlan, WorldSituation};

/// What a situation brings with it.
struct Chapter {
    motto: &'static str,
    limbs: [&'static str; 5],
    own: &'static [NationalFocus],
    /// The burden a country starts with; one of its own focuses lifts it.
    spirits: &'static [crate::strategy::FocusSpirit],
}
/// The tree of one country. Called once a country; the result lives as long as the game.
pub(super) fn tree(plan: &'static WorldPlan) -> FocusTree {
    let chapter = chapter(plan.situation);
    let mut own: Vec<NationalFocus> = goals(plan);
    own.extend(chapter.own);
    for f in SHARED_OWN {
        let mut f = *f;
        // Where a neighbourhood or a trade is meant, it is the country's own.
        f.more = match f.id {
            "home_neighbours" => keep(vec![R::Region(plan.region, 6)]),
            "home_mediator" => keep(vec![R::Region(plan.region, 4)]),
            "home_workshops" => keep(vec![R::Factory(plan.sells[0])]),
            "home_brand" => keep(vec![R::Factory(plan.sells[1])]),
            "home_middle_income" => keep(vec![R::Factory(plan.sells[0])]),
            _ => f.more,
        };
        own.push(f);
    }
    FocusTree {
        country: plan.code,
        motto: chapter.motto,
        limbs: chapter.limbs,
        trunk: TRUNK,
        own: keep(own),
        late: LATE,
        spirits: chapter.spirits,
        letters: LETTERS,
    }
}
fn keep<T>(list: Vec<T>) -> &'static [T] {
    Vec::leak(list)
}
/// The three goals of the country's table, as steps of the plan.
fn goals(plan: &'static WorldPlan) -> Vec<NationalFocus> {
    let low = plan.code.to_lowercase();
    let step = |n: usize| -> &'static str { String::leak(format!("{low}_{n}")) };
    let limbs = [STA, WOR, ECO];
    let after: [&'static [&'static str]; 3] = [
        &["open_government"],
        &["foreign_service"],
        &["growth_compact"],
    ];
    (plan.agendas.iter().enumerate())
        .map(|(i, a)| {
            let gives = a.effects.iter().map(|(kind, v, place)| match place {
                Some(region) => R::Region(region, *v),
                None => R::Gain(*kind, *v),
            });
            focus(
                step(i + 1),
                limbs[i],
                a.name,
                a.icon,
                [120, 130, 160][i],
                a.text,
            )
            .all(after[i])
            .gives(keep(gives.collect()))
            .lean(10)
        })
        .collect()
}
#[rustfmt::skip]
const TRUNK: [crate::strategy::FocusTrunk; 12] = [
    local("Fiscal Review", "The treasury reviews revenue, spending and debt in every ministry.", &[]),
    local("Power Supply Programme", "Repairs, new generating capacity and lower losses in the grid.", &[]),
    local("Strategic Grain Reserve", "Storage and guaranteed purchases secure supply after poor harvests.", &[]),
    local("Export Promotion Agency", "Trade offices, insurance and credit help firms sell abroad.", &[]),
    local("Open Budget Initiative", "Budgets and public contracts are published for general scrutiny.", &[]),
    local("Civil Service Reform", "Appointment by examination and regular pay improve the administration.", &[]),
    local("Basic Social Programme", "Primary health care and support for the poorest households.", &[]),
    local("Expansion of the Foreign Service", "Additional embassies and trained staff widen diplomatic contact.", &[]),
    local("International Conference Programme", "The capital hosts regional summits and specialised conferences.", &[]),
    local("Signals Intelligence Unit", "A small unit monitors communications relevant to national security.", &[]),
    local("Review of the Armed Forces", "Personnel, equipment and supply are checked against actual needs.", &[]),
    local("Joint Command Structure", "Army, navy and air force plan and operate under one command.", &[]),
];
/// The part everybody shares, whatever the situation.
#[rustfmt::skip]
const SHARED_OWN: &[NationalFocus] = &[
    focus("home_workshops", ECO, "Support for Established Industries", "factory", 130, "Credit and training go to the branches in which the country already has skills and customers.").all(&["growth_compact"])
        .gives(&[R::Gain(E::Income, 5), R::Group(G::Labour, 3)]).lean(8),
    focus("home_open_door", ECO, "Trade Liberalisation", "door_open", 120, "Tariffs and import licences are reduced. Exporters gain, protected producers lose their shelter.").all(&["home_workshops"]).not(&["home_own_brands"])
        .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 9), R::Group(G::Business, 6), R::Group(G::Farmers, -5)]).lean(4),
    focus("home_own_brands", ECO, "Domestic Preference Policy", "lock", 120, "Public contracts and credit favour national firms. Trading partners object.").all(&["home_workshops"]).not(&["home_open_door"])
        .gives(&[R::Law(S::NationalChampion), R::Gain(E::Production, 3), R::Group(G::Labour, 5), R::World(-2)]),
    focus("home_roads", ECO, "Trunk Road Programme", "path", 160, "All-weather roads link the provinces to the capital and to the main border crossings.").any(&["home_open_door", "home_own_brands"])
        .gives(&[R::Tech("trunk_routes"), R::Gain(E::Income, 6), R::Gain(E::Administration, 2)]).lean(6),
    focus("home_lenders", ECO, "Programme with International Lenders", "receipt", 100, "New loans are paid out against spending limits and administrative reform.").all(&["growth_compact"]).not(&["home_no_lenders"])
        .gives(&[R::Gain(E::Cash, 45), R::Gain(E::Approval, -4), R::Gain(E::Administration, 3)]),
    focus("home_no_lenders", ECO, "Balanced Budget Without Loans", "coins", 110, "Spending is held to domestic revenue. Public services grow more slowly.").all(&["growth_compact"]).not(&["home_lenders"])
        .gives(&[R::Gain(E::Income, 5), R::Legitimacy(4), R::Gain(E::PublicMood, -1), R::Gain(E::Prestige, 2)]),
    mission("home_brand", ECO, "Export Diversification", "package", "Conclude trade agreements with four partners.").all(&["export_offensive"])
        .needs(&[C::TradePartners(4)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),

    focus("home_schools", SOC, "Universal Primary Schooling", "graduation", 140, "School buildings, trained teachers and a national curriculum in every district.").all(&["social_contract"])
        .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -15)]).lean(12),
    focus("home_clinics", SOC, "Rural Health and Vaccination Service", "first_aid", 130, "District clinics receive refrigeration, staff and a regular supply of vaccines.").all(&["social_contract"])
        .gives(&[R::Tech("modern_pharmacology"), R::Gain(E::Approval, 4), R::Unrest(-3)]).lean(8),
    focus("home_one_language", SOC, "Single Administrative Language", "book", 110, "One language is used in offices and courts. Administration is simpler, minorities protest.").all(&["home_schools"]).not(&["home_many_languages"])
        .gives(&[R::Gain(E::Administration, 5), R::Unrest(6), R::Group(G::CivilService, 5)]),
    focus("home_many_languages", SOC, "Minority Language Rights", "users_three", 120, "Schools and offices serve citizens in regional languages. Administration costs more.").all(&["home_schools"]).not(&["home_one_language"])
        .gives(&[R::Unrest(-8), R::Legitimacy(4), R::Group(G::Civic, 5), R::Gain(E::Administration, -2)]).lean(6),
    focus("home_abroad", SOC, "Remittances and Labour Migration", "envelope", 90, "Cheaper transfers and consular protection for citizens who work abroad.").any(&["home_clinics", "harvest_guarantee"])
        .gives(&[R::Gain(E::Income, 7), R::Gain(E::PublicMood, 1), R::Letter("home_returners", 900)]),

    focus("home_councils", STA, "Elected Local Councils", "map_pin", 140, "Water, markets and local roads pass to elected councils with their own budgets.").all(&["civil_service"]).not(&["home_governors"])
        .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-7), R::Group(G::Civic, 5), R::Loyalty(-3)]).lean(6),
    focus("home_governors", STA, "Appointed Provincial Governors", "bank", 120, "Governors answer to the capital. Policy is applied evenly, local demands are heard less.").all(&["civil_service"]).not(&["home_councils"])
        .gives(&[R::Gain(E::Administration, 6), R::Loyalty(6), R::Unrest(5)]),
    focus("home_watchdog", STA, "Anti-Corruption Agency", "scales", 130, "An independent agency audits ministries and public contracts and can bring charges.").all(&["home_books"])
        .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(6), R::Group(G::Business, -4), R::Gain(E::Cash, 15)]).lean(6),
    focus("home_books", STA, "Public Accounts Reform", "book", 90, "All state income and spending is recorded in one published budget.").all(&["open_government"])
        .gives(&[R::Gain(E::Administration, 3), R::Legitimacy(3)]).lean(4),
    focus("home_ballot", STA, "Transition to Competitive Elections", "calendar", 160, "Parties are legalised and an elected parliament forms the next government.").all(&["home_books"]).open(&[C::Unelected]).not(&["home_strong_hand"])
        .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::Loyalty(-8), R::World(6)]),
    focus("home_strong_hand", STA, "Consolidation of Executive Power", "crown", 110, "Senior posts go to loyal officials and the succession is settled within the leadership.").all(&["home_books"]).open(&[C::Unelected]).not(&["home_ballot"])
        .gives(&[R::Loyalty(9), R::Succession(7), R::Unrest(4), R::World(-2)]).lean(8),
    focus("home_handover", STA, "Constitutional Safeguards", "gavel", 150, "A constitutional court and fixed rules for the transfer of power after elections.").all(&["home_books"]).open(&[C::Elected])
        .gives(&[R::Legitimacy(8), R::Gain(E::Approval, 4), R::Law(S::ConstitutionalCourt)]).lean(12),

    focus("home_neighbours", WOR, "Border Cooperation", "handshake", 110, "Joint border commissions settle crossings, grazing and trade with the neighbours.").all(&["foreign_service"])
        .gives(&[R::World(2)]).lean(8),
    focus("home_big_friend", WOR, "Security Partnership with a Major Power", "anchor", 120, "Training and equipment from a larger state in exchange for political support.").all(&["home_neighbours"]).not(&["home_no_blocs"])
        .gives(&[R::Gain(E::Procurement, 6), R::Gain(E::Army, 4), R::Gain(E::InfluenceGain, 10), R::Legitimacy(-3)]).lean(2),
    focus("home_no_blocs", WOR, "Non-Aligned Foreign Policy", "globe", 120, "Equal relations with all major powers and membership of no military bloc.").all(&["home_neighbours"]).not(&["home_big_friend"])
        .gives(&[R::World(5), R::Gain(E::EnvoyEffect, 5), R::Gain(E::Prestige, 4)]).lean(2),
    focus("home_mediator", WOR, "Mediation Service", "peace", 160, "The foreign ministry offers a venue and staff for negotiations between other states.").all(&["summit_circuit"])
        .gives(&[R::Gain(E::Prestige, 7), R::World(3), R::Gain(E::Tension, -2)]),

    focus("home_few_good", ARM, "Professional Armed Forces", "medal", 140, "A smaller volunteer force with regular pay and longer training.").all(&["force_review"]).not(&["home_everyone_serves"])
        .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 6), R::Gain(E::Procurement, 4)]).lean(4),
    focus("home_everyone_serves", ARM, "Broader Conscription", "users", 130, "More recruits are called up each year. Employers and universities lose young staff.").all(&["force_review"]).not(&["home_few_good"])
        .gives(&[R::Gain(E::Army, 7), R::Gain(E::Readiness, 6), R::Group(G::Professionals, -4)]),
    focus("home_helmets", ARM, "Peacekeeping Contingent", "globe", 130, "A trained battalion is made available for international peacekeeping missions.").any(&["home_few_good", "home_everyone_serves"])
        .gives(&[R::Commander, R::Gain(E::Prestige, 5), R::Gain(E::Cash, 12)]).lean(4),
];
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("home_phone_money", ECO, "Mobile Payments", "device_mobile", 140, "Licences for payments by mobile phone extend banking to areas without branches.").any(&["home_roads", "home_lenders", "home_no_lenders"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Income, 9), R::Gain(E::Research, 2), R::Group(G::Business, 4)]).lean(8),
        focus("home_middle_income", ECO, "Industrial Upgrading", "gear", 190, "Support shifts from low-cost production to better equipment and quality standards.").all(&["home_roads"]).needs(&[C::Finished(18)])
            .gives(&[R::Gain(E::Production, 3), R::Gain(E::Income, 8)]).lean(6),
        focus("home_sun", ECO, "Solar Power Programme", "leaf", 160, "Falling prices for solar panels allow a rapid expansion of generation.").all(&["energy_security"]).not(&["home_dig"]).needs(&[C::Finished(19)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 8), R::World(2)]).lean(6),
        focus("home_dig", ECO, "New Resource Extraction", "mountains", 160, "Licences are issued for new deposits. Local communities oppose the projects.").all(&["energy_security"]).not(&["home_sun"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::Income, 12), R::Gain(E::EnergyCapacity, 4), R::Unrest(6)]),
        focus("home_weather", SOC, "Climate Adaptation Plan", "waves", 170, "Weather monitoring, resistant seed and water storage protect harvests.").any(&["harvest_guarantee", "home_clinics"]).needs(&[C::Finished(15)])
            .gives(&[R::Tech("earth_observation"), R::Gain(E::FoodCapacity, 6), R::Gain(E::Cash, -20), R::World(2)]).lean(4),
        focus("home_big_city", SOC, "Metropolitan Development Plan", "buildings", 180, "Public transport, sewerage and housing for rapidly growing cities.").any(&["home_abroad", "home_many_languages", "home_one_language"]).needs(&[C::Finished(20)])
            .gives(&[R::Spirit("home_city_air"), R::Gain(E::Administration, 3), R::Gain(E::Cash, -15)]),
        focus("home_square", STA, "Police Accountability Act", "megaphone", 120, "Complaints against the police are investigated independently and recordings are admitted.").any(&["home_councils", "home_governors", "home_watchdog"]).needs(&[C::Finished(14)])
            .gives(&[R::Legitimacy(5), R::Unrest(-4), R::Group(G::Civic, 6), R::Letter("home_crowd", 500)]).lean(4),
        focus("home_seat", WOR, "Campaign for a Security Council Seat", "star", 180, "Diplomatic missions seek support for a two-year term on the Security Council.").any(&["home_no_blocs", "home_big_friend", "home_mediator"]).needs(&[C::Finished(16), C::Prestige(25)])
            .gives(&[R::Gain(E::Prestige, 8), R::Gain(E::InfluenceGain, 15), R::World(3)]).lean(4),
        focus("home_drones", ARM, "Unmanned Aircraft Programme", "airplane", 150, "Reconnaissance aircraft without crews extend surveillance at low cost.").any(&["home_helmets", "joint_command"]).needs(&[C::Finished(23)])
            .gives(&[R::Gain(E::Air, 5), R::Gain(E::Combat, 6)]).lean(4),
        focus("home_next", STA, "Youth and Digital Education Strategy", "student", 200, "Digital skills, vocational training and research posts for a new generation.").any(&["home_handover", "home_ballot", "home_strong_hand"]).needs(&[C::Finished(20)])
            .gives(&[R::Gain(E::Research, 4), R::Gain(E::Prestige, 5), R::Unrest(-5)]),
    ],
    spirits: &[
        spirit("home_city_air", "Urban Services", "buildings", "Better transport and longer business hours raise urban productivity.", &[(E::Production, 2), (E::PublicMood, 1)], End::Years(10)),
    ],
    letters: &[
        letter("home_crowd", "Occupation of the Central Square", "Protests against rising prices have become a permanent camp in the capital. The organisers demand talks with the government.", &[
            ("Open negotiations", &[R::Unrest(-8), R::Legitimacy(4), R::Loyalty(-3)]),
            ("Clear the square", &[R::Unrest(6), R::Loyalty(5), R::Legitimacy(-7), R::World(-3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LETTERS: &[FocusLetter] = &[
    letter("home_returners", "Returning Migrants Seek Business Licences", "Citizens returning from abroad wish to invest their savings in new firms. They ask for land and faster licences.", &[
        ("Introduce fast-track licences", &[R::Gain(E::Income, 6), R::Gain(E::Research, 2), R::Group(G::CivilService, -4)]),
        ("Keep the regular procedure", &[R::Group(G::CivilService, 4), R::Gain(E::Approval, 2), R::Gain(E::Income, -2)]),
    ]),
];
fn chapter(situation: WorldSituation) -> &'static Chapter {
    match situation {
        WorldSituation::Broken => &BROKEN_YEARS,
        WorldSituation::OilState => &OIL_YEARS,
        WorldSituation::AfterPlan => &PLAN_YEARS,
        WorldSituation::RichAndCalm => &CALM_YEARS,
        WorldSituation::Island => &ISLE_YEARS,
        WorldSituation::Inland => &INLAND_YEARS,
        WorldSituation::Young => &YOUNG_YEARS,
        WorldSituation::Middle => &MIDDLE_YEARS,
    }
}
#[rustfmt::skip]
static BROKEN_YEARS: Chapter = Chapter {
    motto: "Restore the authority of the state",
    limbs: ["Reconstruction", "Relief", "State Authority", "Foreign Relations", "Security Forces"],
    own: &[
        focus("broken_talks", STA, "Negotiations with Armed Groups", "handshake", 120, "Commanders are offered political participation in exchange for a ceasefire.").all(&["open_government"]).not(&["broken_victory"])
            .gives(&[R::EndSpirit("broken_state"), R::Unrest(-10), R::Legitimacy(5), R::Group(G::Security, -5)]).lean(8),
        focus("broken_victory", STA, "Military Campaign Against Armed Groups", "sword", 150, "The army is expanded to regain control of the whole territory by force.").all(&["open_government"]).not(&["broken_talks"])
            .gives(&[R::EndSpirit("broken_state"), R::Gain(E::Army, 6), R::Unrest(7), R::Infamy(4), R::Loyalty(5)]),
        focus("broken_guns", ARM, "Disarmament and Reintegration", "gear", 130, "Fighters hand in weapons and receive training, tools or public employment.").any(&["broken_talks", "broken_victory"])
            .gives(&[R::Unrest(-8), R::Gain(E::Income, 5), R::Group(G::Civic, 4), R::Gain(E::Cash, -15)]).lean(10),
        focus("broken_home", SOC, "Return of Displaced Persons", "house", 160, "Transport, seed and building material for families returning to their homes.").all(&["broken_guns"])
            .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::PublicMood, 2), R::World(3)]).lean(8),
        mission("broken_quiet", STA, "Restoration of Public Order", "peace", "Reduce unrest below thirty while the country is at peace.").all(&["broken_guns"])
            .needs(&[C::Peace, C::UnrestBelow(30)]).gives(&[R::Legitimacy(8), R::Gain(E::Income, 10)]),
    ],
    spirits: BROKEN,
};
#[rustfmt::skip]
static OIL_YEARS: Chapter = Chapter {
    motto: "Prepare the economy for lower oil revenue",
    limbs: ["Oil and Industry", "Social Provision", "Government", "Foreign Relations", "Armed Forces"],
    own: &[
        focus("oil_share", ECO, "Citizens' Dividend from Oil", "coins", 100, "Part of the oil revenue is paid directly to households.").all(&["growth_compact"]).not(&["oil_wells"])
            .gives(&[R::EndSpirit("oil_only"), R::Gain(E::PublicMood, 2), R::Unrest(-6), R::Gain(E::Income, -4)]).lean(2),
        focus("oil_wells", ECO, "Expansion of Oil Production", "drop", 150, "Investment in new fields and in higher recovery from existing ones.").all(&["growth_compact"]).not(&["oil_share"])
            .gives(&[R::EndSpirit("oil_only"), R::Factory(Good::Oil), R::Gain(E::Income, 7), R::Group(G::Business, 4)]).lean(8),
        focus("oil_guests", SOC, "Migrant Worker Protection", "users", 130, "Contracts, wages and passports of foreign workers are placed under state supervision.").any(&["oil_share", "oil_wells"])
            .gives(&[R::World(5), R::Group(G::Labour, 6), R::Group(G::Business, -5), R::Legitimacy(2)]),
        focus("oil_refinery", ECO, "Refining and Petrochemicals", "factory", 180, "Crude oil is processed at home and exported as fuel and chemical products.").any(&["oil_share", "oil_wells"])
            .gives(&[R::Factory(Good::Chemicals), R::Gain(E::Income, 8)]).lean(8),
        mission("oil_free", ECO, "Economic Diversification", "star", "Reach six trade agreements and a public debt below forty percent of output.").all(&["oil_refinery"])
            .needs(&[C::TradePartners(6), C::DebtBelow(40)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
    ],
    spirits: OIL,
};
#[rustfmt::skip]
static PLAN_YEARS: Chapter = Chapter {
    motto: "Complete the transition from the planned economy",
    limbs: ["Economic Transition", "Society", "Institutions", "Foreign Relations", "Armed Forces"],
    own: &[
        focus("plan_sell", ECO, "Rapid Privatisation", "handshake", 110, "State firms are sold within a short period. Revenue is high, oversight is weak.").all(&["growth_compact"]).not(&["plan_slow"])
            .gives(&[R::EndSpirit("plan_rust"), R::Gain(E::Cash, 40), R::Gain(E::Income, 6), R::Group(G::Labour, -7), R::Legitimacy(-3)]).lean(4),
        focus("plan_slow", ECO, "Restructuring Before Sale", "gear", 170, "State firms are modernised and keep most of their workers before any sale.").all(&["growth_compact"]).not(&["plan_sell"])
            .gives(&[R::EndSpirit("plan_rust"), R::Factory(Good::Machinery), R::Group(G::Labour, 6), R::Gain(E::Cash, -20)]).lean(4),
        focus("plan_archive", STA, "Opening of the Security Archives", "eye", 130, "Citizens may read the files kept on them. Former officers are vetted for public posts.").all(&["home_books"])
            .gives(&[R::Legitimacy(6), R::Group(G::Civic, 6), R::Group(G::Security, -6), R::Service(B::CounterIntelligence, 5)]),
        focus("plan_standards", WOR, "Adoption of Common Market Standards", "scroll", 180, "Product, competition and banking law is aligned with that of large export markets.").any(&["plan_sell", "plan_slow"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 9), R::Gain(E::Approval, -2)]).lean(8),
        mission("plan_done", ECO, "Completion of Economic Transition", "coins", "Reach approval of fifty-five and a public debt below sixty percent of output.").all(&["plan_standards"])
            .needs(&[C::Approval(55), C::DebtBelow(60)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
    ],
    spirits: PLAN,
};
#[rustfmt::skip]
static CALM_YEARS: Chapter = Chapter {
    motto: "Maintain prosperity with an ageing population",
    limbs: ["Economy", "Welfare", "Institutions", "Foreign Policy", "Defence"],
    own: &[
        focus("calm_later", SOC, "Higher Retirement Age", "calendar", 120, "The retirement age rises in steps to limit pension costs. Unions oppose the reform.").all(&["social_contract"]).not(&["calm_newcomers"])
            .gives(&[R::EndSpirit("calm_grey"), R::Gain(E::Income, 9), R::Gain(E::Approval, -6), R::Group(G::Labour, -6)]),
        focus("calm_newcomers", SOC, "Skilled Immigration Programme", "users_three", 120, "Work permits for health care, construction and engineering relieve labour shortages.").all(&["social_contract"]).not(&["calm_later"])
            .gives(&[R::EndSpirit("calm_grey"), R::Gain(E::Production, 3), R::Unrest(4), R::Group(G::Business, 5)]).lean(4),
        focus("calm_lab", ECO, "Precision Engineering Research", "flask", 170, "Joint institutes of universities and manufacturers develop specialised machinery.").any(&["calm_later", "calm_newcomers"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Research, 5)]).lean(10),
        focus("calm_help", WOR, "Development Aid Commitment", "heart", 120, "A fixed share of the budget is spent on health, water and education abroad.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Prestige, 6), R::World(5), R::Gain(E::Cash, -30)]).lean(4),
        mission("calm_model", STA, "International Policy Reputation", "star", "Reach approval of sixty and prestige of thirty.").all(&["calm_help"])
            .needs(&[C::Approval(60), C::Prestige(30)]).gives(&[R::Gain(E::InfluenceGain, 15), R::Gain(E::Prestige, 5)]),
    ],
    spirits: CALM,
};
#[rustfmt::skip]
static ISLE_YEARS: Chapter = Chapter {
    motto: "Overcome distance and small size",
    limbs: ["Economy", "Society", "Government", "Foreign Relations", "Coastal Defence"],
    own: &[
        focus("isle_hotels", ECO, "Tourism Development", "mountains", 130, "Airport, hotels and training create jobs. Coastal land comes under pressure.").all(&["growth_compact"]).not(&["isle_banks"])
            .gives(&[R::EndSpirit("isle_far"), R::Factory(Good::Services), R::Gain(E::Income, 6), R::Group(G::Civic, -3)]).lean(8),
        focus("isle_banks", ECO, "Offshore Financial Centre", "bank", 100, "Low taxes and confidential accounts attract foreign firms and foreign criticism.").all(&["growth_compact"]).not(&["isle_hotels"])
            .gives(&[R::EndSpirit("isle_far"), R::Gain(E::Income, 14), R::World(-4), R::Legitimacy(-3)]),
        focus("isle_storm", SOC, "Storm Protection Programme", "waves", 150, "Building codes, shelters and early warning reduce damage from storms.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Administration, 4), R::Gain(E::Cash, -12)]).lean(8),
        focus("isle_fish", ECO, "Fisheries Protection", "anchor", 140, "Patrol vessels and licences enforce the exclusive economic zone.").any(&["isle_hotels", "isle_banks"])
            .gives(&[R::Gain(E::Navy, 3), R::Gain(E::FoodCapacity, 7), R::Gain(E::Income, 4)]).lean(4),
        mission("isle_flag", WOR, "Small State Diplomacy", "flag", "Reach prestige of fifteen and three trade agreements.").all(&["isle_fish"])
            .needs(&[C::Prestige(15), C::TradePartners(3)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 10)]),
    ],
    spirits: ISLE,
};
#[rustfmt::skip]
static INLAND_YEARS: Chapter = Chapter {
    motto: "Secure routes to foreign markets",
    limbs: ["Trade Routes", "Society", "Government", "Neighbour Relations", "Border Defence"],
    own: &[
        focus("inland_rail", ECO, "Rail Link to a Foreign Port", "train", 180, "A joint railway with the neighbours gives exporters access to the sea.").all(&["growth_compact"]).not(&["inland_air"])
            .gives(&[R::EndSpirit("inland_shut"), R::Gain(E::Income, 11), R::Gain(E::Cash, -25), R::World(2)]).lean(6),
        focus("inland_air", ECO, "Air Freight Hub", "airplane", 130, "Cold storage and cargo flights carry perishable and high-value exports.").all(&["growth_compact"]).not(&["inland_rail"])
            .gives(&[R::EndSpirit("inland_shut"), R::Gain(E::Income, 7), R::Factory(Good::Services)]).lean(4),
        focus("inland_water", SOC, "Headwater Management", "drop", 150, "Dams and irrigation on the upper rivers. Downstream states demand consultation.").all(&["social_contract"])
            .gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::FoodCapacity, 5), R::World(-2)]).lean(6),
        focus("inland_transit", WOR, "Simplified Transit Customs", "signature", 140, "A single customs document replaces separate checks along the transit route.").any(&["inland_rail", "inland_air"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 7), R::Gain(E::Administration, 3)]).lean(6),
        mission("inland_friends", WOR, "Transit Security", "handshake", "Reach four trade agreements while the country is at peace.").all(&["inland_transit"])
            .needs(&[C::TradePartners(4), C::Peace]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
    ],
    spirits: INLAND,
};
#[rustfmt::skip]
static YOUNG_YEARS: Chapter = Chapter {
    motto: "Raise schooling, health and food production",
    limbs: ["Development", "Education and Health", "Government", "Foreign Relations", "Armed Forces"],
    own: &[
        focus("young_fields", ECO, "Fertiliser and Seed Programme", "grains", 120, "Subsidised inputs reach smallholders before the planting season.").all(&["growth_compact"]).not(&["young_mine"])
            .gives(&[R::EndSpirit("young_debt"), R::Gain(E::FoodCapacity, 10), R::Group(G::Farmers, 8), R::Gain(E::Cash, -15)]).lean(10),
        focus("young_mine", ECO, "Mining Concessions", "mountains", 110, "Foreign companies receive long leases in exchange for advance payments and roads.").all(&["growth_compact"]).not(&["young_fields"])
            .gives(&[R::EndSpirit("young_debt"), R::Factory(Good::Metals), R::Gain(E::Cash, 30), R::Unrest(5)]),
        focus("young_girls", SOC, "Girls' Education Programme", "student", 140, "Stipends and school transport raise the attendance of girls.").all(&["home_schools"])
            .gives(&[R::Law(S::EqualRights), R::Gain(E::Research, 2), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -4)]).lean(8),
        focus("young_nets", SOC, "Malaria Control Programme", "first_aid", 120, "Treated bed nets and rapid diagnosis reduce illness and lost working days.").all(&["home_clinics"])
            .gives(&[R::Gain(E::Production, 2), R::Gain(E::Approval, 4), R::World(2)]).lean(8),
        mission("young_fed", SOC, "Food Security", "grains", "Reach approval of fifty-five while the country is at peace.").all(&["harvest_guarantee"])
            .needs(&[C::Approval(55), C::Peace]).gives(&[R::Gain(E::PublicMood, 2), R::Legitimacy(6)]),
    ],
    spirits: YOUNG,
};
#[rustfmt::skip]
static MIDDLE_YEARS: Chapter = Chapter {
    motto: "Turn growth into broader prosperity",
    limbs: ["Industry", "Society", "Government", "Foreign Policy", "Armed Forces"],
    own: &[
        focus("mid_zone", ECO, "Export Processing Zones", "factory", 130, "Tax exemptions attract assembly plants. Labour law is applied only in part.").all(&["growth_compact"]).not(&["mid_wages"])
            .gives(&[R::EndSpirit("mid_gap"), R::Factory(Good::Consumer), R::Gain(E::Income, 7), R::Group(G::Labour, -7)]).lean(6),
        focus("mid_wages", ECO, "National Minimum Wage", "coins", 120, "A statutory minimum wage raises household incomes and labour costs.").all(&["growth_compact"]).not(&["mid_zone"])
            .gives(&[R::EndSpirit("mid_gap"), R::Gain(E::PublicMood, 2), R::Group(G::Labour, 8), R::Group(G::Business, -6)]).lean(4),
        focus("mid_hills", SOC, "Water Supply for Informal Settlements", "drop", 140, "Mains water, drainage and land titles for settlements at the edge of the cities.").all(&["social_contract"])
            .gives(&[R::Unrest(-7), R::Gain(E::Approval, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("mid_union", WOR, "Regional Market Integration", "users_three", 160, "Common tariffs and standards with neighbouring countries enlarge the market.").any(&["mid_zone", "mid_wages"])
            .gives(&[R::Gain(E::Income, 8), R::World(4), R::Gain(E::EnvoyEffect, 5)]).lean(6),
        mission("mid_club", WOR, "Recognition as an Emerging Economy", "star", "Reach prestige of thirty and five trade agreements.").all(&["mid_union"])
            .needs(&[C::Prestige(30), C::TradePartners(5)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 15)]),
    ],
    spirits: MIDDLE,
};
type Spirits = &'static [crate::strategy::FocusSpirit];
#[rustfmt::skip]
const BROKEN: Spirits = &[spirit("broken_state", "Fragmented Authority", "warning", "Armed groups collect taxes and control roads in parts of the country.", &[(E::Income, -8), (E::PublicMood, -1)], End::Open).opening()];
#[rustfmt::skip]
const OIL: Spirits = &[spirit("oil_only", "Dependence on Oil", "drop", "Public revenue follows the oil price, and other industries receive little investment.", &[(E::Production, -2)], End::Open).opening()];
#[rustfmt::skip]
const PLAN: Spirits = &[spirit("plan_rust", "Obsolete State Industry", "factory", "Large plants lost their guaranteed customers and work far below capacity.", &[(E::Production, -2), (E::Income, -3)], End::Open).opening()];
#[rustfmt::skip]
const CALM: Spirits = &[spirit("calm_grey", "Ageing Population", "users", "Pension and care costs rise faster than the workforce.", &[(E::Income, -4)], End::Open).opening()];
#[rustfmt::skip]
const ISLE: Spirits = &[spirit("isle_far", "High Freight Costs", "boat", "Distance from large markets makes imports and exports expensive.", &[(E::Income, -5)], End::Open).opening()];
#[rustfmt::skip]
const INLAND: Spirits = &[spirit("inland_shut", "No Access to the Sea", "path", "Trade depends on transit through neighbouring countries.", &[(E::Income, -5)], End::Open).opening()];
#[rustfmt::skip]
const YOUNG: Spirits = &[spirit("young_debt", "Inherited Foreign Debt", "receipt", "Interest on old loans takes a large share of public revenue.", &[(E::Income, -5), (E::Research, -1)], End::Open).opening()];
#[rustfmt::skip]
const MIDDLE: Spirits = &[spirit("mid_gap", "Regional Inequality", "buildings", "Incomes in the large cities have grown much faster than elsewhere.", &[(E::PublicMood, -1)], End::Open).opening()];
