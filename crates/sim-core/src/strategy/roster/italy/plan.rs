//! Italy. Background: a founder of the euro with the largest public debt in Europe,
//! small family firms that sell to the whole world, a wide gap between north and south,
//! many short governments, few births and a long coast facing the Balkans and Africa.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ITA",
    motto: "A great economy with short-lived governments",
    limbs: ["Industry and Finance", "Family and Society", "Government in Rome", "The Mediterranean", "The Armed Forces"],
    trunk: [
        local("Prepare for Euro Cash", "Adapt shops, banks and wages to the new European currency.", &[]),
        local("Electricity Imports", "Secure power from neighbours, since the country has closed its own nuclear plants.", &[]),
        local("Regional Farm Products", "Protect the quality of wine, oil and cheese with strict inspection.", &[R::Group(G::Farmers, 4)]),
        local("Fashion and Design", "Expand the export of clothing, shoes and furniture.", &[R::Factory(Good::Consumer)]),
        local("Open Public Records", "Give citizens access to public documents to rebuild trust in the state.", &[R::Legitimacy(3)]),
        local("Cut Red Tape", "Reduce the number of forms and stamps that citizens and firms need.", &[]),
        local("Support for Families", "Help families who care for children and elderly relatives at home.", &[]),
        local("Stronger Foreign Office", "Give diplomats clear priorities and better resources.", &[]),
        local("Host European Summits", "Invite European leaders to Italy for regular consultations.", &[R::Region("europe", 3)]),
        local("Domestic Intelligence", "Improve surveillance of organised crime and foreign agents.", &[]),
        local("Review Military Bases", "Close unnecessary barracks and reduce the number of senior posts.", &[]),
        local("Joint Defence Staff", "Coordinate the army, navy, air force and Carabinieri under one command.", &[]),
    ],
    late: LATE,
    own: &[
        focus("ita_1", ECO, "Continue Privatisation", "receipt", 140, "Sell state shares in motorways, telephones and food companies to reduce debt.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Cash, 60), R::Gain(E::Administration, 3), R::Group(G::Business, 5), R::Group(G::Labour, -4)]).lean(8),
        focus("ita_books", ECO, "Reduce the Public Debt", "scales", 160, "Cut a debt that exceeds a year's national output, although voters will resist savings.").all(&["ita_1"]).not(&["ita_promises"])
            .gives(&[R::EndSpirit("ita_debt"), R::Gain(E::Income, 10), R::Gain(E::Approval, -5), R::Unrest(4)]).lean(10),
        focus("ita_promises", ECO, "Tax Cuts and Pensions", "signature", 100, "Promise lower taxes and higher pensions, a popular course that strains the budget.").all(&["ita_1"]).not(&["ita_books"])
            .gives(&[R::Gain(E::Approval, 7), R::Party(12), R::Gain(E::Cash, -45), R::Letter("ita_auditors", 700)]).lean(-4),
        focus("ita_districts", ECO, "Industrial Districts", "wrench", 140, "Support towns where many small firms specialise in the same product.").any(&["ita_books", "ita_promises"])
            .gives(&[R::Spirit("ita_workshops"), R::Factory(Good::Machinery), R::Group(G::Business, 5)]).lean(8),
        focus("ita_champions", ECO, "Large National Companies", "buildings", 160, "Use state guidance and credit to build a few strong industrial groups.").any(&["ita_books", "ita_promises"]).not(&["ita_small_firms"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Vehicles), R::Factory(Good::Steel), R::Group(G::Labour, 4)]),
        focus("ita_small_firms", ECO, "Ease Small Business Rules", "storefront", 140, "Relax employment rules that apply to firms with more than fifteen workers.").any(&["ita_books", "ita_promises"]).not(&["ita_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 9), R::Group(G::Labour, -7), R::Factory(Good::Consumer)]),
        focus("ita_grid", ECO, "Strengthen the Power Grid", "lightning", 170, "Modernise the network and its links abroad to reduce the risk of a nationwide blackout.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 6), R::Tech("smart_grids"), R::Toward("FRA", 3)]),
        focus("ita_fast_line", ECO, "High-Speed Railway", "train", 200, "Connect Milan, Rome and Naples with fast trains.").all(&["export_offensive"])
            .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Income, 5)]).lean(6),
        mission("ita_workbench", ECO, "Machinery Export Drive", "gear_six", "Sell more machinery than you buy, with an industry level of twenty-four.").all(&["ita_districts"])
            .needs(&[C::Exports(Good::Machinery), C::Industry(Good::Machinery, 24)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),

        focus("ita_3", SOC, "Develop the South", "map", 150, "Invest in the poorer south to reduce a gap that has existed since unification in 1861.").all(&["social_contract"])
            .gives(&[R::EndSpirit("ita_two_speeds"), R::Gain(E::Cash, -35), R::Unrest(-4), R::Legitimacy(3)]).lean(10),
        focus("ita_clans", SOC, "Fight the Mafia", "gavel", 160, "Give prosecutors full support, in memory of the judges murdered in 1992.").all(&["ita_3"]).not(&["ita_accommodate"])
            .gives(&[R::Legitimacy(8), R::Service(B::CounterIntelligence, 1), R::Group(G::Civic, 7), R::Group(G::Security, 4), R::Unrest(3)]).lean(10),
        focus("ita_accommodate", SOC, "Tolerate Organised Crime", "eye_slash", 70, "Leave organised crime alone for quick growth and votes, at a heavy cost to legitimacy.").all(&["ita_3"]).not(&["ita_clans"])
            .gives(&[R::Gain(E::Income, 5), R::Party(8), R::Legitimacy(-9), R::Group(G::Civic, -8)]).lean(-18),
        focus("ita_cradles", SOC, "Family Benefits", "heart", 150, "Extend parental leave to raise one of the lowest birth rates in Europe.").any(&["ita_3", "harvest_guarantee"])
            .gives(&[R::Law(S::FamilyLeave), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5), R::Group(G::Faith, 5)]),
        focus("ita_brains", SOC, "Bring Back Researchers", "graduation", 150, "Offer posts and laboratories to scientists who have left for foreign universities.").any(&["ita_cradles", "ita_clans"])
            .gives(&[R::Gain(E::Research, 4), R::Tech("research_parks"), R::Group(G::Professionals, 6)]),
        focus("ita_channels", SOC, "Media Ownership Rules", "television", 110, "Limit political control over television and require owners to disclose their interests.").all(&["social_contract"])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(4), R::Party(-6), R::Group(G::Civic, 6)]),
        focus("ita_landings", SOC, "Reception on Lampedusa", "boat", 120, "Provide shelter and legal work for migrants who arrive by sea.").any(&["ita_channels", "ita_3"]).not(&["ita_push_back"])
            .gives(&[R::Law(S::GuestWorkers), R::World(3), R::Region("north_africa", 3), R::Group(G::Faith, 5), R::Gain(E::Approval, -4)]),
        focus("ita_push_back", SOC, "Stop Migrant Boats", "barricade", 90, "Pay Libya to hold back migrant boats, against humanitarian criticism.").any(&["ita_channels", "ita_3"]).not(&["ita_landings"])
            .gives(&[R::Law(S::ClosedBorders), R::Foothold("LBY", 8), R::World(-3), R::Party(9), R::Group(G::Faith, -6)]),

        focus("ita_ballot", STA, "Electoral Reform", "scroll", 130, "Introduce proportional representation to widen the governing majority.").all(&["open_government"]).open(&[C::Elected])
            .gives(&[R::Law(S::ProportionalBallot), R::Gain(E::LegislativeSupport, 5), R::Legitimacy(-2)]),
        focus("ita_strong_premier", STA, "A Stronger Prime Minister", "castle_turret", 160, "Give governments the powers they need to last a full five-year term.").all(&["open_government"]).not(&["ita_grand_coalition"])
            .gives(&[R::Gain(E::Administration, 5), R::Party(8), R::Wing(Wing::Reform, 5), R::Group(G::Civic, -4)]),
        focus("ita_grand_coalition", STA, "A Broad Coalition", "users_four", 120, "Bring most parties into government for stability, although decisions take longer.").all(&["open_government"]).not(&["ita_strong_premier"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Unrest(-5), R::Party(-5), R::Gain(E::Administration, -2)]),
        focus("ita_regions", STA, "Powers for the Regions", "map_pin", 150, "Give the regions control over health, schools and local taxes.").any(&["ita_strong_premier", "ita_grand_coalition"])
            .gives(&[R::Law(S::FederalStates), R::Unrest(-3), R::Group(G::Farmers, 4), R::Group(G::CivilService, -4)]),
        focus("ita_night", STA, "Seize Power", "eye", 50, "Suspend parliament and rule by force, against the constitution.").open(&[C::Unelected])
            .gives(&[R::Spirit("ita_balcony"), R::World(-8), R::Unrest(6), R::Group(G::Security, 7)]).lean(-10),
        focus("ita_april", STA, "Restore the Republic", "flag_banner", 90, "Return to parliamentary government in the spirit of the liberation of 1945.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(7), R::Gain(E::Prestige, 4)]).lean(20),

        focus("ita_2", WOR, "Mediterranean Partnership", "anchor", 140, "Expand trade and talks with the countries of North Africa.").all(&["foreign_service"])
            .gives(&[R::Region("north_africa", 6), R::Gain(E::Prestige, 3), R::Gain(E::EnvoyEffect, 5)]).lean(12),
        focus("ita_founders", WOR, "Founder of Europe", "star", 140, "Work for closer union with the other signatories of the Treaty of Rome.").all(&["ita_2"]).not(&["ita_own_way"])
            .gives(&[R::Cohesion(9), R::Toward("DEU", 5), R::Toward("FRA", 5), R::Gain(E::Income, 4)]).lean(8),
        focus("ita_own_way", WOR, "Independent Diplomacy", "handshake", 130, "Cultivate both Moscow and Washington, at the expense of unity with Paris and Berlin.").all(&["ita_2"]).not(&["ita_founders"])
            .gives(&[R::Toward("RUS", 9), R::Toward("USA", 6), R::Toward("DEU", -4), R::Toward("FRA", -5), R::Gain(E::InfluenceGain, 5)]),
        focus("ita_adriatic", WOR, "Stability in the Balkans", "waves", 140, "Support Albania and Macedonia and promote talks across the Adriatic.").all(&["summit_circuit"])
            .gives(&[R::Foothold("ALB", 14), R::Foothold("MKD", 6), R::Heat(F::Balkans, -10), R::Talks(F::Balkans, 14)]).lean(10),
        focus("ita_pipes", WOR, "Mediterranean Gas Pipelines", "gas_pump", 160, "Secure gas from Algeria and Libya through pipelines under the sea.").any(&["ita_founders", "ita_own_way"])
            .gives(&[R::Foothold("DZA", 8), R::Foothold("LBY", 10), R::Gain(E::EnergyCapacity, 6), R::Factory(Good::Gas)]),
        focus("ita_debt_of_empire", WOR, "Return the Axum Obelisk", "seal", 90, "Give back the monument taken from Ethiopia in 1937.").any(&["ita_2", "summit_circuit"])
            .gives(&[R::Foothold("ETH", 12), R::Foothold("ERI", 5), R::Region("africa", 2), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -6)]),
        mission("ita_our_sea", WOR, "Leader in the Mediterranean", "compass", "Hold three states of the southern shore in the sphere.").all(&["ita_2"])
            .needs(&[C::Region("north_africa", 3)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5), R::Factory(Good::Services)]),
        mission("ita_balkan_peace", WOR, "Peace in the Balkans", "dove", "See the Western Balkans cool below eighteen, or settled.").all(&["ita_adriatic"])
            .needs(&[C::Quiet(F::Balkans, 18)]).gives(&[R::Gain(E::Prestige, 6), R::Region("europe", 3), R::Gain(E::EnvoyEffect, 5)]),

        focus("ita_volunteers", ARM, "End Conscription", "t_shirt", 140, "Replace compulsory service with a professional army.").all(&["force_review"]).not(&["ita_keep_draft"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 3), R::Gain(E::Army, -4), R::Gain(E::Approval, 3)]).lean(6),
        focus("ita_keep_draft", ARM, "Keep National Service", "users_three", 100, "Maintain a year of service that brings young men from all regions together.").all(&["force_review"]).not(&["ita_volunteers"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Gain(E::Approval, -4), R::Legitimacy(3)]),
        focus("ita_flat_top", ARM, "A New Aircraft Carrier", "sailboat", 190, "Build a carrier that can also support humanitarian missions.").all(&["ita_volunteers"])
            .gives(&[R::Gain(E::Navy, 12), R::Factory(Good::Arms), R::Gain(E::Cash, -30), R::Gain(E::Prestige, 3)]),
        focus("ita_carabinieri", ARM, "Carabinieri Missions Abroad", "shield_star", 150, "Send military police to help restore order after conflicts.").all(&["joint_command"])
            .gives(&[R::Commander, R::Region("africa", 2), R::Gain(E::Army, 5), R::Group(G::Security, 5)]).lean(6),
    ],
    spirits: &[
        spirit("ita_debt", "High Public Debt", "mountains", "Interest payments take a large share of tax revenue.", &[(E::Income, -8), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("ita_two_speeds", "The North-South Divide", "arrows_left_right", "Income and services in the south lag far behind the north.", &[(E::PublicMood, -1), (E::Production, -1)], End::Open).opening(),
        spirit("ita_workshops", "Successful Small Firms", "wrench", "Specialised family firms are winning orders around the world.", &[(E::Production, 2), (E::Income, 5)], End::Years(12)),
        spirit("ita_balcony", "Rule by Mass Rallies", "megaphone", "Compulsory loyalty and censorship weigh on public life.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("ita_auditors", "Auditors from Brussels", "European auditors have found that the budget does not match actual spending. They ask for full figures and a plan to reduce the deficit.", &[
            ("Publish the full figures", &[R::Gain(E::Income, 9), R::Gain(E::Approval, -6), R::Cohesion(4)]),
            ("Dispute their findings", &[R::Gain(E::Approval, 3), R::Gain(E::Cash, -30), R::Toward("DEU", -7)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("ita_scrap_the_old", STA, "A New Generation", "hammer", 160, "Replace long-serving politicians with younger reformers, which divides the party.").any(&["ita_strong_premier", "ita_ballot"]).not(&["ita_professors"]).needs(&[C::Year(2013)])
            .gives(&[R::Party(12), R::Wing(Wing::Reform, 7), R::Wing(Wing::OldGuard, -6), R::Gain(E::LegislativeSupport, -5)]),
        focus("ita_professors", STA, "A Cabinet of Experts", "book", 140, "Appoint economists without party ties to carry out unpopular reforms.").any(&["ita_grand_coalition", "ita_books"]).not(&["ita_scrap_the_old"]).needs(&[C::Year(2011), C::DebtAbove(100)])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 9), R::Gain(E::Approval, -7), R::Letter("ita_minister_cries", 60)]),
        focus("ita_bridge", ECO, "Bridge to Sicily", "path", 210, "Build a bridge across the Strait of Messina, a costly project discussed for decades.").any(&["ita_fast_line", "ita_3"]).not(&["ita_no_bridge"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Cash, -55), R::Gain(E::Income, 8), R::Gain(E::Prestige, 5), R::Group(G::Labour, 6)]),
        focus("ita_no_bridge", ECO, "Repair Existing Bridges", "hard_hat", 180, "Inspect and renew ageing motorway bridges before starting new projects.").any(&["ita_fast_line", "ita_grid"]).not(&["ita_bridge"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Administration, 3), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -30), R::Legitimacy(4)]).lean(5),
        focus("ita_sun_roof", ECO, "Solar Power in the South", "leaf", 180, "Install solar panels on farms and public buildings across the sunny south.").any(&["ita_grid", "ita_pipes"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 6), R::Law(S::GreenTransition)]),
        focus("ita_grey_nation", SOC, "An Ageing Society", "house", 190, "Raise the pension age and expand remote medical care for the elderly.").any(&["ita_cradles", "ita_brains"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("telemedicine"), R::Law(S::LaterPension), R::Gain(E::Income, 7), R::Unrest(5)]),
        focus("ita_africa_plan", WOR, "Partnership with Africa", "globe", 190, "Offer African states investment in return for cooperation on energy and migration.").any(&["ita_pipes", "ita_debt_of_empire", "ita_push_back"]).needs(&[C::Year(2019)])
            .gives(&[R::Region("africa", 4), R::Region("north_africa", 4), R::Gain(E::Cash, -20), R::Gain(E::EnergyCapacity, 3)]),
        focus("ita_beauty", SOC, "Protect Cultural Heritage", "church", 210, "Restore monuments and museums, and manage tourism more carefully.").any(&["ita_grey_nation", "ita_africa_plan", "ita_sun_roof"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("ita_open_museum"), R::Gain(E::Prestige, 6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("ita_open_museum", "Heritage Tourism", "bank", "Restored sites attract more visitors and income.", &[(E::Income, 9), (E::EnvoyEffect, 5)], End::Years(15)),
    ],
    letters: &[
        letter("ita_minister_cries", "The Pension Reform", "The minister for labour has presented a higher pension age. Unions announce strikes, while lenders warn against any retreat.", &[
            ("Carry out the reform", &[R::Gain(E::Income, 7), R::Unrest(8), R::Legitimacy(3)]),
            ("Soften the reform", &[R::Gain(E::Approval, 5), R::Gain(E::Income, -5), R::Group(G::Labour, 5)]),
        ]),
    ],
};
