//! Canada. Background: Quebec voted on leaving in 1980 and 1995 and stayed, the second
//! time by about a point; five sixths of the exports go to one neighbour; the budget
//! balances again after deep cuts; the Senate is appointed; the cod grounds off
//! Newfoundland have been closed since 1992; Nunavut was created in 1999; and treaties
//! with the First Nations are still being written.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CAN",
    motto: "A stable federation beside a superpower",
    limbs: ["Energy, Timber and Grain", "Health and Society", "Unity and Government", "America and the World", "Defence and Peacekeeping"],
    trunk: [
        local("Use of the Budget Surplus", "Decide priorities for the first lasting federal surplus in a generation.", &[]),
        local("Northern Hydropower", "Expand dams in the north to supply cheap and clean electricity.", &[]),
        local("Prairie Grain", "Support grain farmers and storage on the prairies.", &[R::Group(G::Farmers, 4)]),
        local("Cross-Border Car Industry", "Speed up deliveries between car plants on both sides of the American border.", &[R::Factory(Good::Vehicles)]),
        local("Access to Information", "Give citizens a right to request government documents in both official languages.", &[]),
        local("A Professional Civil Service", "Rely on experienced officials who remain in office when governments change.", &[]),
        local("Winter Emergency Plan", "Keep shelters, roads and transport working through extreme cold.", &[]),
        local("Patient Diplomacy", "Use Canada's reputation for courtesy to open difficult negotiations.", &[]),
        local("Middle Power Cooperation", "Coordinate with other medium-sized states on trade, peace and international law.", &[R::Gain(E::Prestige, 2)]),
        local("Listening Service", "Expand the listening service that follows foreign communications from Ottawa.", &[]),
        local("Review Force Commitments", "Match a force of about sixty thousand to its many missions abroad.", &[]),
        local("Unified Armed Forces", "Improve cooperation between army, navy and air force under one command.", &[R::Commander]),
    ],
    late: LATE,
    own: &[
        focus("can_1", STA, "Rules for a Referendum", "question", 130, "Define by law what counts as a clear question and a clear majority for secession.").all(&["open_government"]).not(&["can_meech"])
            .gives(&[R::EndSpirit("can_two_solitudes"), R::Legitimacy(7), R::Gain(E::Administration, 3), R::Unrest(4), R::Party(4)]).lean(12),
        focus("can_meech", STA, "A New Deal with Quebec", "signature", 190, "Seek agreement among all provinces on greater autonomy, which two earlier attempts failed to reach.").all(&["open_government"]).not(&["can_1"])
            .gives(&[R::EndSpirit("can_two_solitudes"), R::Unrest(-9), R::Law(S::FederalStates), R::Gain(E::InfluenceGain, 4), R::Party(-6)]).lean(6),
        focus("can_elected_senate", STA, "An Elected Senate", "users", 170, "Let voters choose senators, who have so far been appointed by the prime minister.").all(&["civil_service"]).open(&[C::Elected]).not(&["can_sober_senate"])
            .gives(&[R::Legitimacy(8), R::Law(S::OpenRecords), R::Gain(E::Approval, 4), R::Party(-5)]),
        focus("can_sober_senate", STA, "Keep the Senate", "buildings", 90, "Preserve a chamber of experienced members who review laws until the age of seventy-five.").all(&["civil_service"]).open(&[C::Elected]).not(&["can_elected_senate"])
            .gives(&[R::Gain(E::Administration, 4), R::Party(7), R::Group(G::Civic, -4)]).lean(8),
        focus("can_writ", STA, "Call Free Elections", "calendar", 120, "End unelected rule and restore parliamentary government.").all(&["civil_service"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(11), R::Loyalty(-7), R::World(7), R::Toward("USA", 6)]).lean(10),
        focus("can_valley", STA, "A Modern Treaty", "scroll", 160, "Settle the land claims of the Nisga'a, first raised in 1887, with land and self-government.").any(&["can_1", "can_meech"])
            .gives(&[R::EndSpirit("can_treaties"), R::Legitimacy(6), R::Group(G::Civic, 6), R::Gain(E::Cash, -15), R::Gain(E::Prestige, 3)]).lean(10),
        focus("can_sorry", STA, "Apology for the Schools", "book", 150, "Apologise and pay compensation to survivors of the residential schools for indigenous children.").all(&["can_valley"])
            .gives(&[R::Legitimacy(7), R::Unrest(-4), R::Gain(E::Cash, -25), R::World(3), R::Group(G::Faith, -4)]).lean(4),

        focus("can_debt_first", ECO, "Repay the National Debt", "receipt", 140, "Use the surplus to reduce debt before new spending or tax cuts.").all(&["growth_compact"]).not(&["can_tax_cut"])
            .gives(&[R::EndSpirit("can_mortgage"), R::Gain(E::Income, 9), R::Gain(E::Approval, -4), R::Group(G::Labour, -3)]).lean(10),
        focus("can_tax_cut", ECO, "A Large Tax Cut", "percent", 100, "Return a hundred billion dollars to taxpayers and companies over five years.").all(&["growth_compact"]).not(&["can_debt_first"])
            .gives(&[R::EndSpirit("can_mortgage"), R::Gain(E::Approval, 6), R::Gain(E::Income, 5), R::Group(G::Business, 7), R::Group(G::Labour, -5)]).lean(4),
        focus("can_oil_sands", ECO, "Develop the Oil Sands", "gas_pump", 180, "Extract oil from the sands of Alberta, against protest from environmental groups.").all(&["energy_security"]).not(&["can_leave_it"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Oil), R::Gain(E::Income, 8), R::Group(G::Civic, -8), R::Letter("can_pipe", 1100)]).lean(8),
        focus("can_leave_it", ECO, "Limit the Oil Sands", "leaf", 130, "Restrict new oil projects and invest in cleaner industry, to the anger of Alberta.").all(&["energy_security"]).not(&["can_oil_sands"])
            .gives(&[R::Law(S::CleanAir), R::Tech("clean_production"), R::Group(G::Civic, 8), R::Unrest(3), R::World(3)]),
        focus("can_uptown", ECO, "Technology in Waterloo", "device_mobile", 150, "Support young firms that develop mobile devices and software.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Services), R::Gain(E::Research, 3)]).lean(10),
        focus("can_two_by_four", ECO, "Defend the Lumber Trade", "tree", 120, "Challenge American duties on Canadian timber and support the sawmills.").all(&["export_offensive"])
            .gives(&[R::Gain(E::Income, 6), R::Toward("USA", -5), R::Group(G::Labour, 5), R::Factory(Good::Consumer)]).lean(6),
        focus("can_second_customer", ECO, "Trade Across the Pacific", "boat", 160, "Reduce dependence on the American market with exports to Japan, China and South Korea.").all(&["can_two_by_four"])
            .gives(&[R::Offer("JPN", Pact::Trade), R::Toward("CHN", 7), R::Toward("KOR", 6), R::Gain(E::Income, 5)]).lean(8),
        mission("can_wheat_king", ECO, "Grain Export Drive", "grains", "Export grain with an industry level of twelve.").all(&["harvest_guarantee"])
            .needs(&[C::Exports(Good::Grain), C::Industry(Good::Grain, 12)]).gives(&[R::Gain(E::Income, 9), R::Group(G::Farmers, 6)]),

        focus("can_medicare", SOC, "Public Health Care", "first_aid", 160, "Invest in public hospitals and shorten waiting times for all patients.").all(&["social_contract"]).not(&["can_fast_lane"])
            .gives(&[R::EndSpirit("can_corridor"), R::Law(S::NationalHealth), R::Gain(E::Cash, -35), R::Gain(E::PublicMood, 1), R::Group(G::Labour, 4)]).lean(10),
        focus("can_fast_lane", SOC, "Private Clinics", "coins", 110, "Allow patients to pay for faster treatment, against criticism from the unions.").all(&["social_contract"]).not(&["can_medicare"])
            .gives(&[R::EndSpirit("can_corridor"), R::Law(S::PrivateCover), R::Group(G::Business, 6), R::Group(G::Labour, -7), R::Gain(E::Income, 4)]),
        focus("can_cod", SOC, "Recovery of the Cod Stocks", "anchor", 140, "Protect fishing grounds and support the coastal towns that have lost their income.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 4), R::Unrest(-3), R::Law(S::CleanAir), R::Gain(E::Cash, -10)]).lean(6),
        focus("can_new_citizens", SOC, "Welcome New Citizens", "suitcase", 140, "Admit two hundred and fifty thousand immigrants a year to strengthen the workforce.").all(&["social_contract"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Production, 2), R::Gain(E::Research, 2), R::Group(G::Faith, -3)]).lean(12),
        focus("can_two_languages", SOC, "Two Official Languages", "book", 100, "Support French and English in schools and strengthen ties with French-speaking countries.").all(&["can_new_citizens"])
            .gives(&[R::Law(S::OpenUniversities), R::Toward("FRA", 6), R::Region("africa", 2), R::Gain(E::Research, 2)]),

        focus("can_2", WOR, "Ban on Landmines", "dove", 130, "Lead efforts to clear landmines and promote the treaty signed in Ottawa in 1997.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Prestige, 7), R::World(4), R::Region("africa", 3), R::Infamy(-4)]).lean(12),
        focus("can_perimeter", WOR, "A Continental Border", "castle_turret", 140, "Coordinate border security with Washington so that trade flows faster.").all(&["foreign_service"]).not(&["can_own_house"])
            .gives(&[R::Toward("USA", 11), R::Gain(E::Income, 7), R::Treaty("USA", D::Trade, D::Transit), R::Group(G::Civic, -6)]).lean(8),
        focus("can_own_house", WOR, "Independence from Washington", "house", 110, "Build stronger ties with Europe to reduce dependence on the United States.").all(&["foreign_service"]).not(&["can_perimeter"])
            .gives(&[R::Toward("USA", -7), R::Toward("DEU", 6), R::Toward("FRA", 6), R::Toward("GBR", 5), R::Party(5)]).lean(4),
        focus("can_haiti", WOR, "Assistance to Haiti", "hand_heart", 140, "Send nurses, police trainers and aid to a French-speaking partner in the Caribbean.").all(&["summit_circuit"])
            .gives(&[R::Foothold("HTI", 12), R::Region("caribbean", 4), R::Gain(E::Cash, -12), R::Gain(E::Prestige, 2)]).lean(6),
        focus("can_havana", WOR, "Relations with Cuba", "tree", 90, "Expand tourism, trade and investment, despite the American embargo.").all(&["summit_circuit"])
            .gives(&[R::Toward("CUB", 13), R::Treaty("CUB", D::Investment, D::Trade), R::Toward("USA", -4)]),
        focus("can_responsibility", WOR, "Responsibility to Protect", "globe", 150, "Promote the principle that states must protect their own people from mass atrocities.").all(&["can_2"])
            .gives(&[R::Gain(E::EnvoyEffect, 6), R::World(3), R::Toward("CHN", -4), R::Toward("RUS", -4), R::Gain(E::Prestige, 4)]),
        mission("can_good_name", WOR, "A Respected Nation", "star", "Reach seventy prestige, with infamy below five.").all(&["can_2"])
            .needs(&[C::Prestige(70), C::InfamyBelow(5)]).gives(&[R::Gain(E::InfluenceGain, 7), R::World(4)]),

        focus("can_peacekeepers", ARM, "Peacekeeping Tradition", "path", 130, "Send observers and troops to monitor ceasefires under the United Nations.").all(&["force_review"]).not(&["can_sharp_end"])
            .gives(&[R::Foothold("BIH", 8), R::Gain(E::Prestige, 5), R::Region("africa", 2), R::Service(B::Analysis, 5)]).lean(10),
        focus("can_sharp_end", ARM, "A Combat-Ready Army", "target", 160, "Accept fewer missions and invest in heavier equipment and training.").all(&["force_review"]).not(&["can_peacekeepers"])
            .gives(&[R::Gain(E::Army, 10), R::Gain(E::Combat, 4), R::Toward("USA", 5), R::Gain(E::Cash, -25)]).lean(4),
        focus("can_helicopter", ARM, "Replace Old Helicopters", "wrench", 170, "Buy new naval helicopters in place of machines that need constant repair.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 5), R::Gain(E::Readiness, 5), R::Factory(Good::Arms)]).lean(8),
        focus("can_3", ARM, "Presence in the Arctic", "compass", 160, "Strengthen patrols, radar and settlements in the far north.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 6), R::Tech("early_warning_radar"), R::Factory(Good::Metals), R::Gain(E::Prestige, 3)]).lean(10),
    ],
    spirits: &[
        spirit("can_two_solitudes", "The Quebec Question", "scales", "The referendum of 1995 failed by only about fifty thousand votes, and the question remains open.", &[(E::InfluenceGain, -4), (E::Income, -3)], End::Open).opening(),
        spirit("can_mortgage", "Federal Debt", "receipt", "About a quarter of tax revenue is spent on interest.", &[(E::Income, -6)], End::Open).opening(),
        spirit("can_corridor", "Hospital Waiting Lists", "clock", "Public care is of high quality, but patients wait months for treatment.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("can_treaties", "Unsettled Land Claims", "map", "Many indigenous nations have never signed a treaty over their land.", &[(E::EnvoyEffect, -3)], End::Open).opening(),
    ],
    letters: &[
        letter("can_pipe", "The Pipeline Dispute", "Alberta wants a pipeline to carry its oil to the Pacific coast. The route crosses the land of forty-six indigenous communities, many of which object. Protesters have begun to block the construction site.", &[
            ("Build the pipeline", &[R::Gain(E::Income, 7), R::Group(G::Civic, -9), R::Unrest(6), R::Party(3)]),
            ("Choose a longer route", &[R::Gain(E::Income, 3), R::Group(G::Civic, 3), R::Gain(E::Cash, -25), R::Unrest(-2)]),
            ("Reject the pipeline", &[R::Group(G::Civic, 8), R::Group(G::Business, -7), R::Unrest(4), R::World(2)]),
        ]),
        letter("can_strait", "A Tanker in the Arctic", "A foreign tanker has passed through the northern strait without permission. Canada regards the route as its own waters, while other states consider it an international passage. Officials ask how to respond.", &[
            ("Provide a friendly escort", &[R::Gain(E::Prestige, 4), R::Toward("USA", 3), R::Party(-3)]),
            ("Protest and send a warship", &[R::Party(7), R::Toward("USA", -8), R::Toward("RUS", 4), R::Gain(E::Navy, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("can_open_strait", ARM, "The Northwest Passage", "sailboat", 170, "Prepare harbours and patrols for shipping as the Arctic ice retreats.").all(&["can_3"]).needs(&[C::Finished(15)])
            .gives(&[R::Letter("can_strait", 150), R::Gain(E::Navy, 8), R::Gain(E::Income, 5), R::Project("great_port")]).lean(10),
        focus("can_carbon", ECO, "A Price on Carbon", "leaf", 150, "Charge for emissions and return part of the revenue to households.").any(&["can_leave_it", "can_oil_sands"]).not(&["can_axe"]).needs(&[C::Finished(19)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("grid_batteries"), R::Group(G::Civic, 6), R::Group(G::Farmers, -5), R::World(3)]).lean(6),
        focus("can_axe", ECO, "Scrap the Carbon Tax", "megaphone", 90, "Abolish the charge on emissions and expand gas production.").any(&["can_leave_it", "can_oil_sands"]).not(&["can_carbon"]).needs(&[C::Finished(19)])
            .gives(&[R::Factory(Good::Gas), R::Gain(E::Income, 7), R::Group(G::Farmers, 6), R::Group(G::Civic, -7), R::World(-3)]).lean(4),
        focus("can_minds", ECO, "Artificial Intelligence", "cpu", 180, "Fund university research into machine learning and attract international firms.").all(&["can_uptown"]).needs(&[C::Finished(16)])
            .gives(&[R::Tech("machine_learning"), R::Gain(E::Research, 5), R::Factory(Good::Services), R::Gain(E::Prestige, 4)]).lean(12),
        focus("can_unmarked", STA, "Residential School Graves", "heart", 160, "Search the grounds of former residential schools and support the communities of the lost children.").all(&["can_sorry"]).needs(&[C::Finished(23)])
            .gives(&[R::Spirit("can_listening"), R::Legitimacy(6), R::Gain(E::Cash, -25), R::Group(G::Faith, -6), R::Unrest(-4)]),
        focus("can_houses", SOC, "Affordable Housing", "key", 180, "Build public homes in cities where prices are beyond the reach of average earners.").any(&["can_medicare", "can_fast_lane", "can_two_languages"]).needs(&[C::Finished(20)])
            .gives(&[R::Law(S::PublicHousing), R::Gain(E::PublicMood, 1), R::Tech("modular_construction"), R::Group(G::Business, -5)]).lean(8),
        focus("can_grid_north", ECO, "Power Line to the Prairies", "lightning", 200, "Carry hydropower from Hudson Bay to the western provinces.").any(&["can_debt_first", "can_tax_cut"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Tech("smart_grids"), R::Gain(E::Income, 5), R::Toward("USA", 3)]).lean(6),
        focus("can_elbows", WOR, "A Firm Line with Washington", "fist", 130, "Answer pressure from the United States with national unity and closer ties to Europe.").any(&["can_own_house", "can_perimeter"]).needs(&[C::Cold("USA", 25), C::Finished(20)])
            .gives(&[R::Spirit("can_elbows"), R::Toward("USA", -6), R::Toward("DEU", 5), R::Toward("FRA", 5), R::Party(8)]).lean(4),
        focus("can_arsenal", ARM, "Higher Defence Spending", "chart_line_up", 190, "Raise the defence budget to two per cent of national output, as allies request.").any(&["can_sharp_end", "can_peacekeepers"]).needs(&[C::Finished(23), C::TensionAbove(25)])
            .gives(&[R::Gain(E::Army, 9), R::Gain(E::Air, 9), R::Factory(Good::Arms), R::Gain(E::Cash, -50), R::Toward("USA", 5)]).lean(4),
    ],
    spirits: &[
        spirit("can_listening", "Reconciliation", "ear", "Indigenous communities are consulted more often, which has improved trust.", &[(E::PublicMood, 1), (E::EnvoyEffect, 5)], End::Years(12)),
        spirit("can_elbows", "Buy Canadian", "fist", "Consumers prefer domestic products, which strengthens local industry.", &[(E::Production, 2), (E::Income, 5)], End::Years(8)),
    ],
    letters: &[],
};
