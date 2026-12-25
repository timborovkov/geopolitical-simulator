//! Argentina. Background: one peso worth one dollar by law since 1991, a second year of
//! recession, foreign debt, a coalition government three weeks in office, provinces
//! that cannot pay wages, unions camped before Congress, and a claim to islands in the
//! South Atlantic that is written into the constitution.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ARG",
    motto: "One peso, one dollar and a recession",
    limbs: ["Peso and Pampas", "Work and Memory", "Nation and Provinces", "The Southern Cone", "The Armed Forces"],
    trunk: [
        local("Fiscal Solvency Law", "Reduce the deficit every year under a law passed in 1999.", &[]),
        local("Neuquen Gas Lines", "Bring gas from Patagonia to homes that still burn bottled gas.", &[]),
        local("Lower Farm Export Costs", "Improve roads, silos and river ports for grain and beef.", &[R::Factory(Good::Grain)]),
        local("Rosario Oilseed Mills", "Export oil and meal instead of raw soybeans.", &[]),
        local("Public Contracts Register", "Publish who sells to the state and at what price.", &[]),
        local("National Roll of Employees", "Count the staff of ministries and provinces and end pay without work.", &[]),
        local("Work Plans for the Jobless", "Pay for public work in towns where factories have closed.", &[]),
        local("San Martin Palace Reform", "Train diplomats to win markets as well as votes.", &[]),
        local("Presidents of the South", "Invite the South American presidents to regular meetings.", &[R::Region("latin_america", 2)]),
        local("Oversight of Intelligence", "A committee of Congress examines the secret funds of the service.", &[]),
        local("Volunteer Army Review", "Check pay, fuel and training five years after conscription ended.", &[]),
        local("Joint Staff in Command", "Give the joint staff real authority over the three services.", &[]),
    ],
    late: LATE,
    own: &[
        focus("arg_3", ECO, "Way Out of the Recession", "trend_up", 140, "Compare every option for growth under or beyond the fixed exchange rate.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Income, 4), R::Gain(E::Influence, 10)]).lean(14),
        focus("arg_peg", ECO, "Convertibility Defended", "lock", 140, "Cut spending and wages so that one peso remains one dollar.").all(&["arg_3"]).not(&["arg_float", "arg_dollar"])
            .gives(&[R::Law(S::FixedAnchor), R::Gain(E::Approval, -6), R::Unrest(6), R::Toward("USA", 4), R::Letter("arg_run", 700)]).lean(4),
        focus("arg_float", ECO, "Orderly End of the Peg", "waves", 170, "Let the peso find its price and convert dollar debts in stages.").all(&["arg_3"]).not(&["arg_peg", "arg_dollar"])
            .gives(&[R::EndSpirit("arg_overvalued"), R::Law(S::GrowthMandate), R::Gain(E::Cash, -45), R::Gain(E::Approval, -6), R::Gain(E::Production, 2)]).lean(2),
        focus("arg_dollar", ECO, "The Dollar as Currency", "coins", 150, "Give up the peso. Prices stay stable, and the central bank loses its tools.").all(&["arg_3"]).not(&["arg_peg", "arg_float"])
            .gives(&[R::EndSpirit("arg_overvalued"), R::Law(S::FixedAnchor), R::Toward("USA", 6), R::Toward("BRA", -7), R::Legitimacy(-4), R::Gain(E::Production, -1)]).lean(-2),
        focus("arg_creditors", ECO, "Longer Terms for the Debt", "receipt", 160, "Exchange old bonds for longer ones and ask lenders to share the loss.").any(&["arg_peg", "arg_float", "arg_dollar"])
            .gives(&[R::Gain(E::Income, 11), R::Toward("ITA", -4), R::Toward("USA", -3), R::Gain(E::Prestige, -3)]).lean(6),
        focus("arg_industry", ECO, "Return of the Workshops", "gear", 160, "Lend to small manufacturers and reopen closed plants.").any(&["arg_float", "export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Consumer), R::Group(G::Labour, 5), R::Gain(E::Cash, -20)]).lean(4),
        mission("arg_growth", ECO, "Recovery Confirmed", "chart", "Reach approval of fifty with public debt below half of output.").all(&["arg_creditors"])
            .needs(&[C::Approval(50), C::DebtBelow(50), C::Finished(8)]).gives(&[R::Gain(E::Income, 8), R::Legitimacy(5)]),

        focus("arg_wages", SOC, "Teachers' Pay Fund", "student", 140, "Pay teachers in the poorest provinces from a national fund.").all(&["social_contract"])
            .gives(&[R::Law(S::NationalSchools), R::Unrest(-4), R::Group(G::Labour, 4), R::Gain(E::Cash, -20)]).lean(10),
        focus("arg_flexible", SOC, "Flexible Labour Law", "swap", 130, "Longer trial periods and wage talks firm by firm, against the unions.").all(&["arg_wages"]).not(&["arg_unions"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Production, 2), R::Group(G::Labour, -9), R::Unrest(5), R::Letter("arg_payments", 330)]).lean(2),
        focus("arg_unions", SOC, "Pact with the Unions", "handshake", 140, "Keep national wage agreements in return for a year without strikes.").all(&["arg_wages"]).not(&["arg_flexible"])
            .gives(&[R::Law(S::FreeUnions), R::Group(G::Labour, 8), R::Group(G::Business, -5), R::Unrest(-4)]).lean(2),
        focus("arg_transfer", SOC, "Income for Every Child", "heart", 160, "Pay a benefit for each child of parents without registered work.").any(&["arg_flexible", "arg_unions"])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::PublicMood, 1), R::Unrest(-5), R::Gain(E::Income, -6)]).lean(4),
        focus("arg_memory", SOC, "Trials of the Dictatorship", "gavel", 160, "Undo the laws and pardons that ended trials for the crimes of 1976 to 1983.").all(&["harvest_guarantee"]).not(&["arg_closed_file"])
            .gives(&[R::Legitimacy(7), R::Group(G::Civic, 8), R::Group(G::Security, -9), R::Gain(E::Prestige, 4)]).lean(2),
        focus("arg_closed_file", SOC, "Pardons Left in Force", "book", 100, "Keep the pardons and laws that closed the trials, for calm in the barracks.").all(&["harvest_guarantee"]).not(&["arg_memory"])
            .gives(&[R::Group(G::Security, 7), R::Group(G::Civic, -8), R::Legitimacy(-4), R::Loyalty(4)]),

        focus("arg_1", STA, "Pact with the Governors", "signature", 130, "Agree on fixed transfers and on limits for provincial debt.").all(&["open_government"])
            .gives(&[R::EndSpirit("arg_provinces"), R::Unrest(-5), R::Gain(E::Income, -4), R::Gain(E::LegislativeSupport, 4)]).lean(14),
        focus("arg_premier", STA, "Chief of Cabinet as Premier", "bank", 200, "Amend the constitution so that Congress can appoint and dismiss a premier.").all(&["arg_1"]).not(&["arg_president", "arg_confederation"]).open(&[C::Elected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::LegislativeSupport, 7), R::Legitimacy(4), R::Group(G::CivilService, -3)]),
        focus("arg_president", STA, "Emergency Powers by Law", "crown", 130, "Congress lends the president its powers over the economy for some years.").all(&["arg_1"]).not(&["arg_premier", "arg_confederation"]).open(&[C::Elected])
            .gives(&[R::Gain(E::Administration, 7), R::Legitimacy(-5), R::Party(4), R::Wing(Wing::OldGuard, 5)]).lean(4),
        focus("arg_confederation", STA, "Taxes to the Provinces", "map_pin", 180, "Let each province raise and answer for its own taxes.").all(&["arg_1"]).not(&["arg_premier", "arg_president"]).open(&[C::Elected])
            .gives(&[R::Law(S::FederalStates), R::Gain(E::Income, -6), R::Unrest(-6), R::Group(G::Farmers, 5)]),
        focus("arg_supreme_court", STA, "Supreme Court Reform", "scales", 160, "Appoint judges after public hearings and end the reliable majority.").any(&["arg_premier", "arg_president", "arg_confederation"])
            .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(7), R::Party(-4)]).lean(4),
        focus("arg_police_reform", STA, "Reform of the Bonaerense", "shield", 160, "Dismiss corrupt officers of the Buenos Aires provincial police.").all(&["civil_service"])
            .gives(&[R::Law(S::CommunityPolicing), R::Unrest(-4), R::Group(G::Security, -6), R::Legitimacy(4)]).lean(2),
        focus("arg_state_of_siege", STA, "State of Siege", "siren", 110, "Suspend rights and give the streets to the armed forces.").open(&[C::Unelected])
            .gives(&[R::Spirit("arg_fear"), R::Loyalty(7), R::World(-7), R::Unrest(8)]).lean(-12),
        focus("arg_never_again", STA, "Return of the Constitution", "calendar", 140, "Hold free elections and put those who broke the constitution on trial.").open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(9), R::World(6), R::Loyalty(-8)]).lean(18),

        focus("arg_2", WOR, "Mercosur Relaunched", "users_three", 150, "Settle disputes over cars, shoes and sugar with Brazil.").all(&["foreign_service"])
            .gives(&[R::Toward("BRA", 9), R::Toward("URY", 6), R::Toward("PRY", 6), R::Gain(E::Income, 4)]).lean(12),
        focus("arg_brasilia", WOR, "Common Market with Brazil", "arrows_left_right", 170, "Coordinate budgets and trade talks and plan a common currency.").all(&["arg_2"]).not(&["arg_washington"])
            .gives(&[R::Cohesion(6), R::Toward("BRA", 8), R::Toward("USA", -5), R::Region("latin_america", 4)]).lean(4),
        focus("arg_washington", WOR, "Trade Pact with Washington", "star", 160, "Seek free trade with the United States ahead of the neighbours.").all(&["arg_2"]).not(&["arg_brasilia"])
            .gives(&[R::Toward("USA", 11), R::Treaty("USA", D::Trade, D::Investment), R::Toward("BRA", -8), R::Cohesion(-4)]),
        focus("arg_islands_talks", WOR, "Cooperation in the Atlantic", "boat", 150, "Share fishing, flights and research with London and leave the claim aside.").all(&["summit_circuit"]).not(&["arg_islands_claim"])
            .gives(&[R::Toward("GBR", 11), R::Gain(E::FoodCapacity, 4), R::Gain(E::Prestige, 3), R::Party(-4)]).lean(4),
        focus("arg_islands_claim", WOR, "Islands Claim at the UN", "megaphone", 130, "Raise the Malvinas, or Falklands, in every forum, by peaceful means.").all(&["summit_circuit"]).not(&["arg_islands_talks"])
            .gives(&[R::Toward("GBR", -9), R::Region("latin_america", 4), R::Party(6), R::Gain(E::Prestige, 2)]).lean(2),
        focus("arg_chile", WOR, "Andean Passes with Chile", "mountains", 150, "Open tunnels, gas lines and mines across the border.").any(&["arg_brasilia", "arg_washington"])
            .gives(&[R::Toward("CHL", 12), R::Offer("CHL", Pact::Nonaggression), R::Gain(E::Income, 5)]).lean(4),

        focus("arg_peacekeepers", ARM, "Peacekeeping Abroad", "peace", 140, "Send trained battalions to missions of the United Nations.").all(&["force_review"]).not(&["arg_south"])
            .gives(&[R::Commander, R::Gain(E::Prestige, 5), R::Gain(E::Cash, 12), R::Toward("CYP", 5)]).lean(4),
        focus("arg_south", ARM, "Patagonia and Antarctica", "compass", 160, "Renew ships, aircraft and bases in the far south.").all(&["force_review"]).not(&["arg_peacekeepers"])
            .gives(&[R::Gain(E::Navy, 8), R::Gain(E::Air, 4), R::Toward("GBR", -3), R::Gain(E::Cash, -25)]),
        focus("arg_aircraft", ARM, "Aircraft Works in Cordoba", "airplane", 180, "Win orders for trainers and maintenance for the old aircraft factory.").any(&["arg_peacekeepers", "arg_south"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Air, 6), R::Group(G::Labour, 4), R::Gain(E::Cash, -25)]).lean(2),
        focus("arg_civil_command", ARM, "Civilians in the Ministry", "briefcase", 140, "Civilian experts write the budget and choose what is bought.").all(&["joint_command"])
            .gives(&[R::Legitimacy(4), R::Gain(E::Procurement, 6), R::Group(G::Security, -4)]).lean(4),
    ],
    spirits: &[
        spirit("arg_overvalued", "Overvalued Peso", "coins", "The fixed rate makes exports dear while neighbours' currencies have fallen.", &[(E::Production, -2), (E::Income, -5)], End::Open).opening(),
        spirit("arg_provinces", "Provinces Without Cash", "map_pin", "Several provinces owe months of wages, and roads are blocked in protest.", &[(E::PublicMood, -1), (E::Income, -3)], End::Open).opening(),
        spirit("arg_fear", "Rule of the Barracks", "lock", "Unmarked cars and lists of forbidden books recall the years before 1983.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("arg_run", "Queues at the Banks", "Savers withdraw dollars faster than the banks can replace them. The economy ministry needs a decision by tonight.", &[
            ("Borrow and keep banks open", &[R::Gain(E::Cash, -35), R::Legitimacy(4), R::Unrest(-3)]),
            ("Limit withdrawals", &[R::Unrest(10), R::Gain(E::Approval, -7), R::Gain(E::Cash, 10)]),
        ]),
        letter("arg_payments", "Unexplained Secret Payments", "An auditor finds payments from the secret funds during the debate on the labour law. Nobody will say who received them.", &[
            ("Order a full inquiry", &[R::Legitimacy(6), R::Party(-8), R::Gain(E::LegislativeSupport, -6)]),
            ("Call the matter secret", &[R::Legitimacy(-8), R::Gain(E::LegislativeSupport, 3), R::Group(G::Civic, -5)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("arg_soy_tax", ECO, "Export Duty on Soy", "plant", 140, "Tax the harvest exports and spend the money in the cities.").any(&["arg_creditors", "arg_industry"]).not(&["arg_soy_free"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Income, 12), R::Group(G::Farmers, -11), R::Unrest(5), R::Group(G::Labour, 4)]),
        focus("arg_soy_free", ECO, "Farm Exports Without Duties", "tractor", 150, "Leave the income with the farmers and expect more sowing in return.").any(&["arg_creditors", "arg_industry"]).not(&["arg_soy_tax"]).needs(&[C::Finished(14)])
            .gives(&[R::Tech("precision_farming"), R::Factory(Good::Grain), R::Group(G::Farmers, 8), R::Group(G::Labour, -4)]),
        focus("arg_shale", ECO, "Shale of the Neuquen Basin", "drop", 200, "Drill the deep shale in Patagonia, with foreign capital and much water.").all(&["energy_security", "arg_creditors"]).needs(&[C::Finished(20)])
            .gives(&[R::Tech("horizontal_drilling"), R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 6), R::Group(G::Civic, -5)]),
        focus("arg_pensions", SOC, "Public Pension System", "hourglass", 170, "Return savings from private pension funds to the state system.").all(&["arg_transfer"]).needs(&[C::Finished(16)])
            .gives(&[R::Law(S::StatePension), R::Gain(E::Cash, 35), R::Group(G::Business, -7), R::Legitimacy(-3)]),
        focus("arg_labs", SOC, "Scientists Come Home", "flask", 170, "Offer posts to researchers who left during the lean years.").any(&["arg_transfer", "arg_memory", "arg_closed_file"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::Research, 5), R::Tech("genome_mapping"), R::Gain(E::Cash, -20)]).lean(6),
        focus("arg_statistics", STA, "Independent Statistics", "chart", 140, "Protect the statistics office from orders about prices and poverty.").all(&["arg_supreme_court"]).needs(&[C::Finished(13)])
            .gives(&[R::Law(S::OpenRecords), R::Gain(E::Administration, 4), R::Legitimacy(4)]).lean(4),
        focus("arg_pacific", WOR, "Trade Across the Pacific", "globe", 170, "Sell food and minerals to Asia through Chilean ports.").all(&["arg_chile"]).needs(&[C::Finished(16)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Toward("CHL", 5)]).lean(4),
        focus("arg_reactor_export", ARM, "Research Reactor Exports", "atom", 180, "Sell small civilian reactors under full international inspection.").any(&["arg_aircraft", "arg_civil_command"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("advanced_reactors"), R::Gain(E::Income, 5), R::Gain(E::Prestige, 5), R::Toward("AUS", 4)]),
    ],
    spirits: &[],
    letters: &[],
};
