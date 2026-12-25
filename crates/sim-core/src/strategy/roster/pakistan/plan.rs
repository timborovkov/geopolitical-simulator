//! Pakistan. Background: a military government three months old, a bomb eighteen months
//! old, sanctions for both, half the budget spent on debt and defence, one river system
//! that waters nearly everything, two languages of rule, many schools without teachers,
//! a war next door in Afghanistan and a line of control where soldiers died last summer.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "PAK",
    motto: "A nuclear state under military rule",
    limbs: ["Canals and Cotton", "Village and Mosque", "The Chief Executive", "Passes and Sea Routes", "The Corps Commanders"],
    trunk: [
        local("Control Public Spending", "Review a budget in which debt service and defence leave little for development.", &[]),
        local("Reduce Power Cuts", "Improve the electricity supply so that homes and factories face fewer outages.", &[]),
        local("Fairer Canal Water", "Repair old canals so that water also reaches farmers at the far end.", &[R::Group(G::Farmers, 4)]),
        local("Sporting Goods Exports", "Support the workshops of Sialkot, which supply footballs to the whole world.", &[R::Factory(Good::Consumer)]),
        local("Room for the Press", "Allow newspapers to publish criticism of government policy.", &[]),
        local("Visible Local Officials", "Require district officers to spend more time in the villages they administer.", &[]),
        local("Village Dispensaries", "Improve staffing and supplies at rural clinics.", &[]),
        local("Rebuild Diplomatic Ties", "Renew contacts with governments that kept their distance after the military takeover.", &[]),
        local("Regional Meetings", "Invite South Asian neighbours to Islamabad for talks on shared concerns.", &[R::Region("south_asia", 2)]),
        local("Expand the Spy Service", "Strengthen the intelligence service's network of informants at home and abroad.", &[]),
        local("Review Army Units", "Inspect equipment and training in every corps.", &[]),
        local("Joint Staff Headquarters", "Plan operations for the army, navy and air force together.", &[R::Loyalty(3)]),
    ],
    late: LATE,
    own: &[
        focus("pak_1", STA, "The Seven-Point Agenda", "television", 90, "Announce a programme of economic recovery, honest government and national unity.").all(&["open_government"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Approval, 4), R::Legitimacy(3)]).lean(12),
        focus("pak_accounts", STA, "Accountability Bureau", "scales", 130, "Prosecute loan defaulters and corrupt officials, against resistance from business and parties.").all(&["pak_1"]).not(&["pak_deal"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(6), R::Gain(E::Cash, 25), R::Group(G::Business, -7), R::Party(-4)]).lean(8),
        focus("pak_deal", STA, "Amnesty for Allies", "handshake", 80, "Drop corruption cases against politicians who agree to support the government.").all(&["pak_1"]).not(&["pak_accounts"])
            .gives(&[R::Party(10), R::Loyalty(6), R::Legitimacy(-7), R::Group(G::Civic, -6)]).lean(-4),
        focus("pak_elections", STA, "Elections on Schedule", "calendar", 170, "Hold the elections required by the Supreme Court within three years.").any(&["pak_accounts", "pak_deal"]).open(&[C::Unelected]).not(&["pak_uniform"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-8), R::World(8), R::Legitimacy(8), R::Toward("USA", 6), R::Toward("GBR", 6)]).lean(10),
        focus("pak_uniform", STA, "Remain Army Chief", "t_shirt", 110, "Hold the presidency and the army command together, despite constitutional objections.").any(&["pak_accounts", "pak_deal"]).open(&[C::Unelected]).not(&["pak_elections"])
            .gives(&[R::Loyalty(10), R::Succession(8), R::World(-3), R::Unrest(4), R::Letter("pak_judge", 1400)]),
        focus("pak_two_terms", STA, "A Full Term in Office", "gavel", 160, "Protect elected governments from early dismissal, which no prime minister has yet escaped.").open(&[C::Elected])
            .gives(&[R::Legitimacy(9), R::Gain(E::Approval, 6), R::Group(G::Security, -6), R::Law(S::ConstitutionalCourt)]).lean(16),
        focus("pak_barracks", STA, "Army Out of Politics", "medal", 150, "Return ministries and state companies to civilian control and concentrate on defence.").all(&["pak_two_terms"]).open(&[C::Elected])
            .gives(&[R::Law(S::VolunteerArmy), R::Group(G::Security, -8), R::Gain(E::Procurement, 6), R::World(4)]),
        focus("pak_districts", STA, "Power to the Districts", "map_pin", 150, "Give elected mayors control over local budgets and police, at the provinces' expense.").all(&["civil_service"])
            .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::Administration, 3), R::Unrest(-4), R::Group(G::Farmers, 3)]).lean(6),

        focus("pak_paris", ECO, "Reschedule Foreign Debt", "signature", 140, "Agree longer repayment terms with creditor states in Paris in return for reforms.").all(&["growth_compact"]).not(&["pak_own_feet"])
            .gives(&[R::EndSpirit("pak_debt"), R::Gain(E::Income, 11), R::Toward("USA", 5), R::Gain(E::Approval, -4)]).lean(12),
        focus("pak_own_feet", ECO, "Privatise State Firms", "vault", 120, "Sell shares in banks, telephones and steel to repay debt while keeping state influence.").all(&["growth_compact"]).not(&["pak_paris"])
            .gives(&[R::EndSpirit("pak_debt"), R::Gain(E::Cash, 60), R::Law(S::NationalChampion), R::Group(G::Labour, -7), R::Group(G::Business, 5)]),
        focus("pak_mills", ECO, "Expand Textile Mills", "factory", 150, "Modernise the cotton mills of Faisalabad and increase cloth production.").any(&["pak_paris", "pak_own_feet"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Factory(Good::Machinery), R::Group(G::Labour, 3)]).lean(10),
        focus("pak_big_dam", ECO, "A Large Dam on the Indus", "waves", 200, "Build a major dam for power and irrigation, despite protest in the downstream provinces.").all(&["energy_security"]).not(&["pak_3"])
            .gives(&[R::Gain(E::EnergyCapacity, 12), R::Gain(E::FoodCapacity, 6), R::Unrest(8), R::Gain(E::Cash, -30)]),
        focus("pak_3", ECO, "Line the Canals", "drop", 160, "Reduce water losses with lined canals and modern irrigation.").all(&["energy_security"]).not(&["pak_big_dam"])
            .gives(&[R::EndSpirit("pak_salt"), R::Tech("drip_irrigation"), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 6)]).lean(8),
        focus("pak_gas", ECO, "Gas from Balochistan", "fire", 140, "Expand the Sui gas field, although local people see little benefit from it.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 5), R::Unrest(4), R::Letter("pak_sui", 600)]),
        focus("pak_truck_road", ECO, "Better Trunk Roads", "truck", 150, "Build modern roads for the lorries that carry most of the country's goods.").all(&["export_offensive"])
            .gives(&[R::Tech("trunk_routes"), R::Gain(E::Income, 7), R::Factory(Good::Vehicles)]),
        mission("pak_cloth", ECO, "Textile Export Drive", "t_shirt", "Export consumer goods with an industry level of thirty-three.").all(&["pak_mills"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 33)]).gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 3)]),

        focus("pak_ghost_schools", SOC, "Staff the Village Schools", "graduation", 150, "Find and close schools that exist only on paper, and place teachers in real ones.").all(&["social_contract"])
            .gives(&[R::EndSpirit("pak_letters"), R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Gain(E::Cash, -20)]).lean(12),
        focus("pak_seminaries", SOC, "Regulate the Seminaries", "book", 140, "Require religious schools to register and teach general subjects, against clerical opposition.").all(&["pak_ghost_schools"]).not(&["pak_blind_eye"])
            .gives(&[R::Group(G::Faith, -9), R::Unrest(5), R::World(4), R::Service(B::CounterIntelligence, 6), R::Legitimacy(3)]).lean(4),
        focus("pak_blind_eye", SOC, "Tolerate Militant Groups", "eye_slash", 80, "Use armed groups for influence in Afghanistan, risking violence and isolation at home.").all(&["pak_ghost_schools"]).not(&["pak_seminaries"])
            .gives(&[R::Foothold("AFG", 12), R::Group(G::Faith, 7), R::Infamy(5), R::World(-4), R::Letter("pak_mosque", 1500)]).lean(-8),
        focus("pak_women", SOC, "Reform the Hudood Laws", "scales", 130, "Change laws that expose women who report assault to prosecution themselves.").any(&["pak_seminaries", "pak_two_terms"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 9), R::Group(G::Faith, -8), R::World(4), R::Legitimacy(3)]).lean(4),
        focus("pak_health_workers", SOC, "Lady Health Workers", "first_aid", 140, "Train fifty thousand women to provide basic health care in villages.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Tech("modern_pharmacology"), R::Group(G::Labour, 4), R::Unrest(-3)]).lean(6),
        focus("pak_land", SOC, "Land Reform", "grains", 170, "Limit large estates and give land to tenants, which earlier reforms failed to achieve.").any(&["pak_health_workers", "pak_3"])
            .gives(&[R::Law(S::LandReform), R::Group(G::Farmers, -8), R::Gain(E::FoodCapacity, 5), R::Unrest(-6), R::Legitimacy(5)]),

        focus("pak_2", WOR, "Alliance with China", "mountains", 130, "Deepen cooperation with Beijing on arms, roads and investment.").all(&["foreign_service"])
            .gives(&[R::Toward("CHN", 10), R::Treaty("CHN", D::Investment, D::Arms), R::Gain(E::Army, 5)]).lean(14),
        focus("pak_phone_call", WOR, "Cooperate with Washington over Afghanistan", "device_mobile", 60, "The United States wants bases, overflights and an end to support for the government in Kabul. Accept in return for aid.").all(&["pak_2"]).not(&["pak_no_thanks"]).needs(&[C::TensionAbove(35)])
            .gives(&[R::Toward("USA", 22), R::Gain(E::Cash, 60), R::Foothold("AFG", -16), R::Group(G::Faith, -9), R::Unrest(7)]).lean(4),
        focus("pak_no_thanks", WOR, "Refuse Foreign Bases", "fist", 90, "Decline Washington's requests for the use of airfields and turn to China and Iran.").all(&["pak_2"]).not(&["pak_phone_call"])
            .gives(&[R::Toward("USA", -14), R::Toward("IRN", 7), R::Toward("CHN", 5), R::Group(G::Faith, 7), R::Gain(E::Prestige, 4)]),
        focus("pak_bus", WOR, "Dialogue with India", "handshake", 140, "Reopen travel and talks with New Delhi, although the generals are sceptical.").all(&["summit_circuit"]).not(&["pak_line"])
            .gives(&[R::Toward("IND", 14), R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -14), R::Group(G::Security, -5), R::Loyalty(-3)]).lean(4),
        focus("pak_line", WOR, "Hold Firm on Kashmir", "flag", 70, "Maintain a hard line towards India, gaining support in the army and raising tension.").all(&["summit_circuit"]).not(&["pak_bus"])
            .gives(&[R::Rivalry("IND"), R::Heat(F::Kashmir, 10), R::Loyalty(7), R::Group(G::Security, 7), R::Toward("IND", -10)]),
        focus("pak_gwadar", WOR, "A Port at Gwadar", "anchor", 190, "Build a deep-water port on the Balochistan coast to serve trade with Central Asia.").any(&["pak_phone_call", "pak_no_thanks", "pak_truck_road"])
            .gives(&[R::Project("great_port"), R::Offer("CHN", Pact::Trade), R::Region("eurasia", 3), R::Gain(E::Income, 5)]).lean(6),
        mission("pak_kashmir_calm", WOR, "Calm in Kashmir", "dove", "See Kashmir cool below thirty, or settled.").all(&["pak_bus"])
            .needs(&[C::Quiet(F::Kashmir, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Income, 10), R::World(4)]),

        focus("pak_strategic_plans", ARM, "Secure the Nuclear Sites", "lock", 140, "Place nuclear scientists and laboratories under strict control to stop leaks of technology.").all(&["force_review"]).not(&["pak_bazaar"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::World(4), R::Infamy(-6), R::Toward("USA", 5), R::Gain(E::Readiness, 4)]).lean(12),
        focus("pak_bazaar", ARM, "Sell Nuclear Technology", "suitcase", 90, "Trade centrifuge designs for money and missiles, at the risk of sanctions if discovered.").all(&["force_review"]).not(&["pak_strategic_plans"])
            .gives(&[R::Toward("PRK", 14), R::Toward("IRN", 8), R::Gain(E::Cash, 45), R::Infamy(16), R::World(-5), R::Letter("pak_confession", 900)]).lean(-20),
        focus("pak_tanks", ARM, "Domestic Tank Production", "shield", 170, "Build main battle tanks at Taxila with foreign designs and components.").any(&["pak_strategic_plans", "pak_bazaar"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Doctrine(Doctrine::Firepower)]).lean(6),
        focus("pak_fighters", ARM, "Build Fighters at Kamra", "airplane", 180, "Assemble fighter aircraft with Chinese help after an American delivery was stopped.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 14), R::Factory(Good::Arms), R::Toward("CHN", 4)]).lean(6),
        focus("pak_blue_helmets", ARM, "Peacekeeping Missions", "globe", 130, "Send large contingents to United Nations operations such as Sierra Leone.").all(&["joint_command"])
            .gives(&[R::Commander, R::Region("africa", 3), R::Gain(E::Prestige, 5), R::Gain(E::Cash, 15)]),
    ],
    spirits: &[
        spirit("pak_debt", "Heavy Foreign Debt", "receipt", "Interest payments absorb much of the budget and limit the country's room for manoeuvre.", &[(E::Income, -8), (E::EnvoyEffect, -4)], End::Open).opening(),
        spirit("pak_letters", "Low Literacy", "book", "Fewer than half of adults can read, which holds back industry and administration.", &[(E::Research, -2), (E::Production, -1)], End::Open).opening(),
        spirit("pak_salt", "Salinity in the Soil", "grains", "Poor drainage has left salt in irrigated fields and reduced harvests.", &[(E::PublicMood, -1)], End::Open).opening(),
    ],
    letters: &[
        letter("pak_judge", "The Chief Justice Refuses", "The Chief Justice was asked to resign and has refused. Lawyers across the country are marching in his support, and courts have stopped work.", &[
            ("Reinstate him", &[R::Legitimacy(9), R::Loyalty(-8), R::Law(S::IndependentCourts), R::Unrest(-6)]),
            ("Declare an emergency", &[R::Unrest(10), R::Legitimacy(-10), R::World(-6), R::Loyalty(5)]),
        ]),
        letter("pak_sui", "Attack on the Gas Pipeline", "Armed men have blown up the main gas line in Balochistan for the third time this month. A tribal leader demands a larger share of the income from the gas and more jobs for local people.", &[
            ("Share the gas revenue", &[R::Unrest(-9), R::Gain(E::Income, -5), R::Legitimacy(5)]),
            ("Send in the army", &[R::Unrest(7), R::Infamy(4), R::Group(G::Security, 5), R::Gain(E::Cash, -10)]),
        ]),
        letter("pak_mosque", "Militants in the Capital", "Armed students from a seminary in Islamabad have occupied a children's library. They threaten shopkeepers who sell music and films. Residents ask the state to act.", &[
            ("Continue to negotiate", &[R::Unrest(-3), R::Legitimacy(-6), R::Group(G::Faith, 4), R::Loyalty(-4)]),
            ("Clear the compound", &[R::Unrest(9), R::Group(G::Faith, -12), R::Loyalty(4), R::World(3)]),
        ]),
        letter("pak_confession", "Nuclear Parts at Sea", "Centrifuge parts found on a ship have been traced to Pakistan's leading nuclear scientist, a national hero. Inspectors in Vienna and officials in Washington want to question him.", &[
            ("Arrange a public confession", &[R::Infamy(-8), R::Gain(E::Approval, -7), R::Toward("USA", 6), R::World(2)]),
            ("Deny any involvement", &[R::Infamy(10), R::World(-7), R::Party(6), R::Toward("USA", -12)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("pak_valley", ARM, "Retake the Swat Valley", "scales", 170, "Send the army against militants who have closed girls' schools near the capital.").any(&["pak_blind_eye", "pak_seminaries"]).not(&["pak_valley_truce"]).needs(&[C::Year(2010), C::UnrestAbove(25)])
            .gives(&[R::Spirit("pak_cleared"), R::Gain(E::Army, -5), R::Unrest(6), R::Legitimacy(7), R::Toward("USA", 5)]).lean(4),
        focus("pak_valley_truce", ARM, "A Truce in the Valley", "broadcast", 90, "Accept the militants' religious courts in return for a ceasefire, at the cost of authority.").any(&["pak_blind_eye", "pak_seminaries"]).not(&["pak_valley"]).needs(&[C::Year(2010), C::UnrestAbove(25)])
            .gives(&[R::Unrest(-4), R::Legitimacy(-9), R::World(-4), R::Group(G::Faith, 6), R::Group(G::Civic, -8)]),
        focus("pak_corridor", ECO, "Corridor to China", "path", 210, "Build roads, power stations and pipelines from Kashgar to the Arabian Sea.").all(&["pak_gwadar"]).not(&["pak_many_doors"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Treaty("CHN", D::Transit, D::Investment), R::Gain(E::Income, 7), R::Toward("IND", -6), R::Toward("USA", -4)]).lean(8),
        focus("pak_many_doors", ECO, "An Open Trading Port", "door_open", 180, "Invite Iran, Oman, Japan and others to invest instead of relying on China alone.").all(&["pak_gwadar"]).not(&["pak_corridor"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::OpenTrade), R::Region("eurasia", 4), R::Toward("IRN", 5), R::Toward("JPN", 7), R::Gain(E::Income, 6)]),
        focus("pak_flood", SOC, "Flood Protection", "waves", 170, "The Indus floods regularly. Buy rescue boats, map the flood plain and improve warnings.").any(&["pak_big_dam", "pak_3"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("earth_observation"), R::Gain(E::Administration, 4), R::Gain(E::Cash, -25), R::Group(G::Farmers, 6), R::World(2)]),
        focus("pak_solar", ECO, "Rooftop Solar Power", "leaf", 160, "Encourage homes and businesses to install solar panels.").any(&["pak_gas", "pak_big_dam", "pak_3"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 9), R::Group(G::Business, 4)]).lean(6),
        focus("pak_million_trees", SOC, "A Billion Trees", "tree", 180, "Plant forests in the north to protect soil, create jobs and improve the climate.").any(&["pak_land", "pak_flood"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Prestige, 5), R::Gain(E::FoodCapacity, 3), R::Group(G::Labour, 4)]),
        focus("pak_young_country", STA, "A Young Population", "student", 200, "Open education and public life to a generation that makes up most of the country.").any(&["pak_barracks", "pak_uniform", "pak_districts"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("pak_young"), R::Gain(E::Research, 4), R::Unrest(-6), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("pak_cleared", "Order Restored in the Valley", "path", "Schools and shops have reopened under military protection.", &[(E::PublicMood, 1), (E::Covert, 5)], End::Years(8)),
        spirit("pak_young", "A Growing Workforce", "users_three", "More than half the population is under thirty and looking for education and work.", &[(E::Production, 2), (E::Income, 6)], End::Years(12)),
    ],
    letters: &[],
};
