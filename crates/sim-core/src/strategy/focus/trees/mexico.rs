//! Mexico. Background: one party in the presidency for seventy years, an electoral body
//! independent of the government, free trade with the north since 1994, a trade
//! agreement with the European Union just negotiated, a standstill with the Zapatistas
//! in Chiapas, a national university on strike and the cost of the bank rescue.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "MEX",
    motto: "Seventy years of one party and an open future",
    limbs: ["Oil and Assembly Plants", "Villages and Cities", "The Union and the States", "The North and the South", "Army and Security"],
    trunk: [
        local("Fiscal Reserve", "Keep a reserve so that a change of president brings no currency crisis.", &[]),
        local("Electricity for Growth", "Add gas-fired plants and lines before demand outruns supply.", &[R::Tech("combined_cycle")]),
        local("Maize Growers' Support", "Pay smallholders who face imports of cheap maize.", &[R::Group(G::Farmers, 4)]),
        local("Supplier Development", "Help Mexican firms to supply the assembly plants on the border.", &[]),
        local("Federal Transparency Law", "Citizens may ask any federal office for its papers.", &[]),
        local("Career Civil Service", "Posts no longer change hands with every president.", &[]),
        local("Grants for Rural Families", "Pay mothers when children attend school and clinics.", &[]),
        local("Consulates in the North", "Open consulates for the millions of Mexicans in the United States.", &[]),
        local("Tlatelolco Diplomacy", "Host talks on disarmament and Latin American cooperation.", &[R::Region("latin_america", 2)]),
        local("Civilian Intelligence Centre", "Limit political surveillance and work on organised crime.", &[]),
        local("Disaster Relief Plan", "Prepare the army for hurricanes, floods and earthquakes.", &[]),
        local("Defence and Navy Staff", "Two separate ministries plan their operations together.", &[]),
    ],
    late: LATE,
    own: &[
        focus("mex_3", ECO, "Bank Rescue Settlement", "bank", 150, "Settle who pays for the bank rescue and publish the largest loans.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("mex_rescue"), R::Gain(E::Approval, 3), R::Group(G::Business, -4)]).lean(12),
        focus("mex_oil_open", ECO, "Private Partners in Energy", "gas_pump", 170, "Let foreign firms drill and build plants beside the state company.").all(&["mex_3"]).not(&["mex_oil_state"])
            .gives(&[R::Law(S::Concessions), R::Factory(Good::Oil), R::Gain(E::Income, 7), R::Unrest(5), R::Toward("USA", 4)]).lean(2),
        focus("mex_oil_state", ECO, "Investment in the State Firm", "drop", 170, "Leave more profit with the oil company for wells and refineries.").all(&["mex_3"]).not(&["mex_oil_open"])
            .gives(&[R::Law(S::StateMonopoly), R::Factory(Good::Oil), R::Factory(Good::Chemicals), R::Gain(E::Income, -6), R::Group(G::Labour, 5)]).lean(2),
        focus("mex_taxes", ECO, "Broader Tax Base", "receipt", 160, "Tax untaxed goods and large incomes so that oil pays less of the budget.").any(&["mex_oil_open", "mex_oil_state"])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Approval, -6), R::Gain(E::Administration, 3)]).lean(4),
        focus("mex_border_plants", ECO, "Border Assembly Plants", "factory", 140, "Extend tax relief for plants that assemble goods for the north.").all(&["export_offensive"]).not(&["mex_inland"])
            .gives(&[R::Factory(Good::Consumer), R::Gain(E::Income, 7), R::Group(G::Labour, -4), R::Toward("USA", 3)]).lean(2),
        focus("mex_inland", ECO, "Industry for the South", "train", 180, "Build roads, rail and ports across the Isthmus of Tehuantepec.").all(&["export_offensive"]).not(&["mex_border_plants"])
            .gives(&[R::Project("rail_network"), R::Gain(E::Income, 5), R::Unrest(-4), R::Gain(E::Cash, -30)]),

        focus("mex_university", SOC, "End of the University Strike", "student", 130, "Settle the long strike over fees at the national university.").all(&["social_contract"])
            .gives(&[R::EndSpirit("mex_strike"), R::Gain(E::Research, 2), R::Group(G::Civic, 4)]).lean(12),
        focus("mex_accords", SOC, "San Andres Accords", "handshake", 160, "Write the indigenous rights agreed in 1996 into the constitution.").all(&["mex_university"]).not(&["mex_containment"])
            .gives(&[R::EndSpirit("mex_chiapas"), R::Unrest(-8), R::Legitimacy(6), R::Group(G::Security, -5), R::Letter("mex_delegation", 380)]).lean(2),
        focus("mex_containment", SOC, "Army Kept in Chiapas", "barricade", 120, "Keep soldiers around the Zapatista villages and send aid to others.").all(&["mex_university"]).not(&["mex_accords"])
            .gives(&[R::Group(G::Security, 6), R::Gain(E::FoodCapacity, 3), R::Unrest(4), R::World(-3)]),
        focus("mex_schools", SOC, "Schools Freed from Patronage", "graduation", 160, "Fill teaching posts by examination, against the powerful union.").any(&["mex_accords", "mex_containment"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Group(G::Labour, -7)]).lean(4),
        focus("mex_ejido", SOC, "Credit for Common Land", "plant", 150, "Lend to village land communities that keep their land in common.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 6), R::Group(G::Farmers, 7), R::Gain(E::Cash, -20)]).lean(4),

        focus("mex_1", STA, "Fair Rules for Every Party", "scales", 130, "Equal airtime, checked accounts and an electoral body left alone.").all(&["open_government"])
            .gives(&[R::Legitimacy(6), R::Group(G::Civic, 5), R::Party(-6)]).lean(12),
        focus("mex_machine", STA, "The Old Machine", "users_four", 120, "Use unions, governors and public funds to keep the party in power.").all(&["mex_1"]).not(&["mex_alternation"])
            .gives(&[R::Party(14), R::Wing(Wing::OldGuard, 8), R::Legitimacy(-8), R::Gain(E::LegislativeSupport, 6)]).lean(-2),
        focus("mex_alternation", STA, "Peaceful Change of Power", "calendar", 140, "Prepare state and army for a president of any party.").all(&["mex_1"]).not(&["mex_machine"])
            .gives(&[R::Legitimacy(9), R::World(4), R::Party(-9), R::Wing(Wing::Reform, 7)]).lean(2),
        focus("mex_cabinet", STA, "Cabinet Backed by Congress", "bank", 200, "A new constitution makes ministers answer to Congress and the president.").any(&["mex_machine", "mex_alternation"]).open(&[C::Elected]).not(&["mex_strong"])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::LegislativeSupport, 8), R::Legitimacy(4), R::Wing(Wing::OldGuard, -4)]),
        focus("mex_strong", STA, "Strong Presidency Kept", "crown", 140, "Keep one elected executive for six years and strengthen the ministries.").any(&["mex_machine", "mex_alternation"]).not(&["mex_cabinet"])
            .gives(&[R::Gain(E::Administration, 7), R::Group(G::CivilService, 4), R::Gain(E::LegislativeSupport, -5)]).lean(4),
        focus("mex_states", STA, "Money for the States", "map_pin", 150, "States and towns receive a larger share and must publish their accounts.").all(&["civil_service"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-4), R::Gain(E::Income, -4), R::Gain(E::Administration, 3)]).lean(4),
        focus("mex_decree", STA, "Suspension of Congress", "siren", 110, "Govern by decree with the army in the streets of the capital.").open(&[C::Unelected])
            .gives(&[R::Spirit("mex_silence"), R::Loyalty(7), R::World(-7), R::Unrest(8)]).lean(-10),
        focus("mex_effective", STA, "Effective Suffrage Restored", "megaphone", 140, "Hold free elections and forbid the re-election of the president.").open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("mex_2", WOR, "Trade on Two Oceans", "globe", 150, "Use the agreements with north and south to win partners elsewhere.").all(&["foreign_service"])
            .gives(&[R::Toward("ESP", 6), R::Toward("DEU", 5), R::Toward("JPN", 5), R::Gain(E::Income, 5)]).lean(12),
        focus("mex_north", WOR, "Deeper North American Market", "arrows_left_right", 160, "Propose common development funds, visas for workers and open trucking.").all(&["mex_2"]).not(&["mex_south"])
            .gives(&[R::Toward("USA", 9), R::Toward("CAN", 7), R::Treaty("USA", D::Trade, D::Investment), R::Toward("CUB", -4)]).lean(4),
        focus("mex_south", WOR, "Voice in Latin America", "flag_banner", 160, "Seek trade and political ties from Guatemala to Argentina.").all(&["mex_2"]).not(&["mex_north"])
            .gives(&[R::Region("latin_america", 6), R::Region("north_america", 4), R::Toward("BRA", 6), R::Toward("USA", -5)]).lean(2),
        focus("mex_migration", WOR, "Agreement on Migration", "suitcase", 170, "Ask Washington for legal status and safe crossings for Mexican workers.").any(&["mex_north", "mex_south"]).needs(&[C::Friend("USA", 15)])
            .gives(&[R::Toward("USA", 5), R::Gain(E::Income, 7), R::Gain(E::PublicMood, 1), R::Letter("mex_quota", 360)]).lean(4),
        focus("mex_havana", WOR, "Independent Line on Cuba", "sailboat", 130, "Reject the embargo and keep the embassy in Havana at full strength.").all(&["summit_circuit"])
            .gives(&[R::Toward("CUB", 10), R::Toward("USA", -5), R::Region("caribbean", 4), R::Group(G::Labour, 3)]),
        mission("mex_partners", WOR, "Less Dependence on One Market", "package", "Have eight trade agreements and prestige of thirty-five.").all(&["mex_2"])
            .needs(&[C::TradePartners(8), C::Prestige(35)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 5)]),

        focus("mex_police", ARM, "Federal Police Service", "shield", 160, "Build a trained civilian force and take soldiers off police duty.").all(&["force_review"]).not(&["mex_soldiers"])
            .gives(&[R::Law(S::NationalPolice), R::Unrest(-5), R::Gain(E::Administration, 3), R::Gain(E::Cash, -30)]).lean(4),
        focus("mex_soldiers", ARM, "Army Against the Cartels", "crosshair", 130, "Send troops against traffickers. Abuses and reprisals will follow.").all(&["force_review"]).not(&["mex_police"])
            .gives(&[R::Law(S::Gendarmerie), R::Gain(E::Army, 7), R::Toward("USA", 5), R::Unrest(7), R::Group(G::Civic, -6)]),
        focus("mex_coast", ARM, "Coast and Oilfield Patrol", "anchor", 160, "Buy patrol ships and aircraft for the Gulf platforms and the Pacific.").any(&["mex_police", "mex_soldiers"])
            .gives(&[R::Gain(E::Navy, 9), R::Gain(E::Air, 4), R::Gain(E::Cash, -25)]).lean(4),
        focus("mex_past", ARM, "Files on the Dirty War", "file_text", 150, "Open the files on students and rebels killed or missing since 1968.").all(&["joint_command"])
            .gives(&[R::Legitimacy(7), R::Group(G::Security, -7), R::Group(G::Civic, 6), R::World(2)]),
    ],
    spirits: &[
        spirit("mex_rescue", "Cost of the Bank Rescue", "bank", "The debts of banks saved after 1994 are now carried by the public.", &[(E::Income, -7)], End::Open).opening(),
        spirit("mex_strike", "University on Strike", "student", "The national university has been closed by a strike since April 1999.", &[(E::Research, -3)], End::Years(3)).opening(),
        spirit("mex_chiapas", "Standstill in Chiapas", "mountains", "Troops surround Zapatista villages, and talks have been broken off for years.", &[(E::PublicMood, -1), (E::EnvoyEffect, -2)], End::Open).opening(),
        spirit("mex_silence", "Government Without Congress", "lock", "The chambers are closed, and papers print what the ministry sends.", &[(E::Covert, 9), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("mex_delegation", "A Delegation from Chiapas", "Zapatista delegates want to speak before Congress in person. Some deputies refuse to sit with masked guests.", &[
            ("Open the chamber to them", &[R::Unrest(-5), R::Legitimacy(6), R::Party(-4)]),
            ("Receive them in a committee", &[R::Unrest(3), R::Gain(E::LegislativeSupport, 3), R::Legitimacy(-2)]),
        ]),
        letter("mex_quota", "Offer of Seasonal Visas", "Washington offers visas for farm workers but no status for those who already live there.", &[
            ("Accept the visas", &[R::Gain(E::Income, 5), R::Toward("USA", 4), R::Party(-3)]),
            ("Insist on the whole agreement", &[R::Party(4), R::Toward("USA", -4), R::Gain(E::Prestige, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("mex_competition", ECO, "Competition Authority", "storefront", 170, "Break up monopolies in telephones, cement and television.").all(&["mex_taxes"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Production, 3), R::Group(G::Business, -6), R::Gain(E::PublicMood, 1)]).lean(4),
        focus("mex_oil_fund", ECO, "Oil Income Saved", "vault", 170, "Put income above the planned oil price into a fund for poor years.").all(&["mex_taxes"]).needs(&[C::Finished(17)])
            .gives(&[R::Spirit("mex_fund"), R::Gain(E::Cash, -20), R::Gain(E::Administration, 3)]).lean(4),
        focus("mex_health", SOC, "Health Cover for All", "first_aid", 180, "Insure the half of the population that has no cover through a job.").all(&["mex_schools"]).needs(&[C::Finished(13)])
            .gives(&[R::Law(S::NationalHealth), R::Gain(E::PublicMood, 1), R::Party(5), R::Gain(E::Income, -7)]).lean(6),
        focus("mex_water", SOC, "Water for the Capital", "drop", 180, "Repair leaking mains and refill the ground under a sinking city.").any(&["mex_schools", "mex_ejido"]).needs(&[C::Finished(16)])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
        focus("mex_prosecutor", STA, "Independent Prosecutor", "gavel", 180, "Take prosecution out of the president's hands and protect witnesses.").any(&["mex_cabinet", "mex_strong"]).needs(&[C::Finished(16)])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(8), R::Group(G::Security, -4), R::Party(-5)]).lean(2),
        focus("mex_isthmus", WOR, "Central American Development", "map", 170, "Finance roads and power lines south of the border as far as Panama.").any(&["mex_migration", "mex_havana"]).needs(&[C::Finished(15)])
            .gives(&[R::Region("north_america", 6), R::Toward("GTM", 8), R::Gain(E::Cash, -20), R::Gain(E::Prestige, 4)]),
        focus("mex_drugs_law", ARM, "Drugs as a Health Matter", "pill", 170, "Treat users in clinics and end prison for small amounts.").all(&["mex_coast"]).not(&["mex_arms_pact"]).needs(&[C::Finished(18)])
            .gives(&[R::Law(S::CommunityPolicing), R::Unrest(-7), R::Toward("USA", -6), R::Group(G::Faith, -5)]),
        focus("mex_arms_pact", ARM, "Security Pact with Washington", "handshake", 150, "Accept aircraft, training and shared intelligence against the cartels.").all(&["mex_coast"]).not(&["mex_drugs_law"]).needs(&[C::Finished(18)])
            .gives(&[R::Treaty("USA", D::Intelligence, D::Arms), R::Toward("USA", 7), R::Service(B::Signals, 9), R::Group(G::Civic, -5)]),
    ],
    spirits: &[
        spirit("mex_fund", "Oil Stabilisation Fund", "vault", "Savings from good years cover part of the budget when the price falls.", &[(E::Income, 8), (E::InfluenceGain, 3)], End::Years(12)),
    ],
    letters: &[],
};
