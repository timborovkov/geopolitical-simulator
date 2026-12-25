//! Egypt. Background: the largest Arab country, one river with nearly all the people
//! beside it, an emergency law since 1981, a ruling party that wins every vote, no named
//! successor, a pound tied to the dollar, peace with Israel and close ties with the USA.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "EGY",
    motto: "The most populous Arab state on a single river",
    limbs: ["Pound and Canal", "Bread and School", "The Presidency", "Arabs and the Nile", "The Armed Forces"],
    trunk: [
        local("A Stable Pound", "Support confidence in the Egyptian pound and keep prices predictable.", &[]),
        local("Nile Valley Power Grid", "Maintain electricity supply along the densely settled river valley.", &[]),
        local("Raise Wheat Yields", "Help farmers grow more grain, since about half the country's wheat is imported.", &[R::Group(G::Farmers, 4)]),
        local("Egyptian Cotton Goods", "Spin and sew more long-staple cotton at home instead of exporting it raw.", &[R::Factory(Good::Consumer)]),
        local("Media Management", "Guide newspaper coverage while leaving some room for readers' concerns.", &[]),
        local("Simplify Permits", "Reduce the number of signatures needed for a permit in the central offices of Cairo.", &[]),
        local("Ration Card System", "Supply sugar, oil, rice and tea at low prices to households with ration cards.", &[]),
        local("Professional Diplomats", "Rely on an experienced foreign service to widen contacts in the region.", &[]),
        local("Host Peace Talks", "Invite rival delegations to Red Sea resorts for negotiations on the Middle East.", &[R::Region("middle_east", 3)]),
        local("City Informants", "Collect reports from doormen and local contacts to follow events in the cities.", &[]),
        local("Review the Officer Corps", "Check senior posts and promotions to improve the command structure.", &[]),
        local("Joint Service Command", "Improve coordination between the army, navy, air force and air defence.", &[]),
    ],
    late: LATE,
    own: &[
        focus("egy_judges", STA, "Judges Oversee Elections", "gavel", 130, "Place a judge at every polling station, making the vote fairer and the ruling party weaker.").all(&["open_government"]).not(&["egy_usual"])
            .gives(&[R::Legitimacy(9), R::World(4), R::Party(-6), R::Group(G::Civic, 5), R::Toward("FRA", 3)]).lean(6),
        focus("egy_usual", STA, "Managed Elections", "seal", 70, "Arrange results in favour of the ruling party at the cost of legitimacy.").all(&["open_government"]).not(&["egy_judges"])
            .gives(&[R::Party(9), R::Loyalty(6), R::Legitimacy(-7), R::World(-3)]).lean(6),
        focus("egy_lapse", STA, "End the State of Emergency", "door_open", 140, "Return to ordinary law and limit arrests without a warrant, against the wishes of the security services.").any(&["egy_judges", "egy_usual"]).not(&["egy_renew"])
            .gives(&[R::EndSpirit("egy_emergency"), R::Law(S::WarrantOnly), R::Legitimacy(8), R::Group(G::Security, -9), R::Toward("USA", 4)]).lean(2),
        focus("egy_renew", STA, "Renew the Emergency Law", "clock", 60, "Extend the special powers in force since 1981 for another three years.").any(&["egy_judges", "egy_usual"]).not(&["egy_lapse"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::Group(G::Security, 7), R::Legitimacy(-5), R::Group(G::Civic, -6), R::Letter("egy_cafe", 3000)]).lean(6),
        focus("egy_son", STA, "Prepare the President's Son", "crown", 160, "Give the president's son a leading party role, pleasing business and worrying the generals.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_officer", "egy_names"])
            .gives(&[R::Succession(14), R::Group(G::Business, 7), R::Group(G::Security, -8), R::Legitimacy(-5)]).lean(4),
        focus("egy_officer", STA, "A Successor from the Army", "medal", 130, "Choose the next president from the officer corps, as in every previous succession.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_son", "egy_names"])
            .gives(&[R::Succession(10), R::Loyalty(8), R::Group(G::Business, -5), R::Group(G::Security, 6)]).lean(6),
        focus("egy_names", STA, "Contested Presidential Vote", "list", 180, "Replace the single-candidate referendum with an election between several candidates.").all(&["civil_service"]).open(&[C::Unelected]).not(&["egy_son", "egy_officer"])
            .gives(&[R::Law(S::PresidentialRule), R::Legitimacy(12), R::World(8), R::Loyalty(-10), R::Unrest(3)]).lean(-4),
        focus("egy_leaves", STA, "Presidential Term Limits", "house", 150, "Make sure presidents leave office on time under a constitutional court's supervision.").all(&["civil_service"]).open(&[C::Elected])
            .gives(&[R::Legitimacy(10), R::Law(S::ConstitutionalCourt), R::Gain(E::Prestige, 6), R::Group(G::Security, -5)]).lean(14),
        focus("egy_governors", STA, "Elected Local Councils", "map_pin", 150, "Make governors answer to elected councils instead of only to the president.").any(&["egy_son", "egy_officer", "egy_names", "egy_leaves"])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-5), R::Group(G::Farmers, 4), R::Loyalty(-3)]).lean(4),

        focus("egy_float", ECO, "Float the Pound", "waves", 110, "Let the market set the exchange rate, raising import prices but helping exports.").all(&["growth_compact"]).not(&["egy_hold"])
            .gives(&[R::EndSpirit("egy_peg"), R::Gain(E::Income, 11), R::Gain(E::Approval, -7), R::Unrest(5), R::Factory(Good::Consumer)]).lean(8),
        focus("egy_hold", ECO, "Defend the Dollar Peg", "anchor", 80, "Hold the official rate by spending reserves and restricting imports.").all(&["growth_compact"]).not(&["egy_float"])
            .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Cash, -25), R::Law(S::ManagedTrade), R::Loyalty(4), R::Letter("egy_black_rate", 900)]).lean(4),
        focus("egy_sell_mills", ECO, "Privatise Public Firms", "receipt", 150, "Sell state companies to raise money and attract investors, despite the loss of jobs.").any(&["egy_float", "egy_hold"]).not(&["egy_keep_mills"])
            .gives(&[R::Gain(E::Cash, 60), R::Law(S::SocialMarket), R::Group(G::Business, 7), R::Group(G::Labour, -9), R::Unrest(4)]).lean(4),
        focus("egy_keep_mills", ECO, "Keep State Textile Mills", "factory", 140, "Invest in the state mills at Mahalla to protect jobs, although they lose money.").any(&["egy_float", "egy_hold"]).not(&["egy_sell_mills"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Consumer), R::Group(G::Labour, 8), R::Gain(E::Income, -3)]).lean(6),
        focus("egy_1", ECO, "The Toshka Canal", "drop", 210, "Pump water from Lake Nasser into the desert to create new farmland at great expense.").all(&["energy_security"]).not(&["egy_old_fields"])
            .gives(&[R::Gain(E::FoodCapacity, 10), R::Gain(E::Cash, -40), R::Gain(E::Prestige, 5), R::Letter("egy_toshka", 1800)]).lean(8),
        focus("egy_old_fields", ECO, "Modern Irrigation", "plant", 160, "Introduce drip irrigation in the Nile valley to grow more food with less water.").all(&["energy_security"]).not(&["egy_1"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("drip_irrigation"), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, 7)]).lean(8),
        focus("egy_toll", ECO, "Suez Canal Services", "boat", 180, "Build ports, repair yards and warehouses along the canal to earn more than tolls.").all(&["export_offensive"])
            .gives(&[R::Project("great_port"), R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]).lean(14),
        focus("egy_gas", ECO, "Develop Natural Gas", "fire", 160, "Open new gas fields in the delta and offshore for domestic power and export.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Factory(Good::Gas), R::Gain(E::EnergyCapacity, 6), R::Letter("egy_pipeline", 1500)]).lean(10),
        focus("egy_reef", ECO, "Red Sea and Nile Tourism", "binoculars", 140, "Attract more visitors with cheaper flights and resorts, despite religious criticism.").all(&["egy_toll"])
            .gives(&[R::Gain(E::Income, 8), R::Tech("low_cost_aviation"), R::Group(G::Faith, -3), R::Toward("ITA", 4)]).lean(8),
        mission("egy_cloth", ECO, "Textile Export Drive", "t_shirt", "Export consumer goods with an industry level of twenty-seven.").any(&["egy_keep_mills", "egy_sell_mills"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 27)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 3)]),

        focus("egy_3", SOC, "Private Sector Jobs", "briefcase", 160, "End the promise of a state post for every graduate and support private employment.").all(&["social_contract"])
            .gives(&[R::EndSpirit("egy_corridor"), R::Gain(E::Income, 6), R::Group(G::CivilService, -4), R::Unrest(-5)]).lean(14),
        focus("egy_loaf", SOC, "Bread Subsidy", "grains", 90, "Keep the price of subsidised bread fixed to prevent unrest, at high cost to the budget.").all(&["harvest_guarantee"]).not(&["egy_card"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-8), R::Gain(E::Cash, -30), R::Group(G::Labour, 4)]).lean(6),
        focus("egy_card", SOC, "Targeted Cash Support", "hand_coins", 150, "Replace general subsidies with payments to poor families, which saves money but carries risks.").all(&["harvest_guarantee"]).not(&["egy_loaf"])
            .gives(&[R::Gain(E::Income, 8), R::Tech("electronic_government"), R::Unrest(5), R::Legitimacy(3)]).lean(6),
        focus("egy_lesson", SOC, "Better Pay for Teachers", "graduation", 160, "Raise school standards so that families no longer depend on private lessons.").all(&["egy_3"])
            .gives(&[R::Tech("academy_cities"), R::Gain(E::Research, 4), R::Gain(E::Cash, -20), R::Group(G::Professionals, 5)]).lean(10),
        focus("egy_divorce", SOC, "Divorce Law Reform", "scales", 120, "Allow women to seek a divorce without proof of fault, against conservative opposition.").any(&["egy_loaf", "egy_card"])
            .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 7), R::Group(G::Faith, -7), R::World(3)]).lean(4),
        focus("egy_south", SOC, "Railways for Upper Egypt", "train", 170, "Repair track, brakes and stations on the long lines to the south.").all(&["egy_3"])
            .gives(&[R::Project("rail_network"), R::Unrest(-6), R::Group(G::Farmers, 5), R::Gain(E::Cash, -15)]).lean(8),

        focus("egy_2", WOR, "Lead the Arab League", "buildings", 140, "Use the League's headquarters in Cairo to coordinate Arab policy.").all(&["foreign_service"])
            .gives(&[R::Region("middle_east", 4), R::Region("north_africa", 4), R::Toward("SAU", 6), R::Gain(E::Prestige, 4)]).lean(12),
        focus("egy_aid", WOR, "Alliance with Washington", "handshake", 110, "Accept American military and economic aid in return for close cooperation.").all(&["egy_2"]).not(&["egy_nobodys"])
            .gives(&[R::Toward("USA", 9), R::Gain(E::Army, 7), R::Gain(E::Cash, 30), R::Group(G::Faith, -5)]).lean(10),
        focus("egy_nobodys", WOR, "A Balanced Foreign Policy", "globe", 130, "Build ties with Moscow, Beijing and Paris to reduce dependence on Washington.").all(&["egy_2"]).not(&["egy_aid"])
            .gives(&[R::Toward("CHN", 7), R::Toward("RUS", 7), R::Toward("FRA", 5), R::Toward("USA", -8), R::Gain(E::Prestige, 5)]).lean(2),
        focus("egy_ten", WOR, "Nile Basin Cooperation", "waves", 170, "Agree joint water projects with the upstream states, accepting some limits on use.").all(&["summit_circuit"]).not(&["egy_share"])
            .gives(&[R::Foothold("ETH", 9), R::Foothold("UGA", 7), R::Foothold("SDN", 6), R::Region("africa", 3), R::Gain(E::FoodCapacity, -2)]).lean(6),
        focus("egy_share", WOR, "Defend the 1959 Nile Treaty", "scroll", 80, "Insist on Egypt's fixed share of the water, which the upstream states never accepted.").all(&["summit_circuit"]).not(&["egy_ten"])
            .gives(&[R::Gain(E::FoodCapacity, 5), R::Loyalty(5), R::Foothold("ETH", -8), R::Group(G::Farmers, 5)]).lean(6),
        focus("egy_corniche", WOR, "Mediate in the Levant", "chats", 130, "Let the intelligence service host talks between rival groups in the Levant.").all(&["foreign_service"])
            .gives(&[R::Talks(F::Levant, 16), R::Heat(F::Levant, -10), R::Service(B::HumanSources, 8), R::World(3)]).lean(12),
        mission("egy_levant_calm", WOR, "Calm in the Levant", "dove", "See the Levant cool below thirty, or settled.").all(&["egy_corniche"])
            .needs(&[C::Quiet(F::Levant, 30)]).gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 9), R::World(4)]),
        focus("egy_partners", WOR, "European Trade Agreement", "swap", 150, "Open trade with Europe and seek better access for Egyptian farm goods.").all(&["export_offensive"])
            .gives(&[R::Offer("ITA", Pact::Trade), R::Offer("FRA", Pact::Trade), R::Treaty("DEU", D::Investment, D::Technology), R::Gain(E::Income, 4)]).lean(8),

        focus("egy_one_tank", ARM, "Build Tanks Under Licence", "shield", 160, "Assemble American-designed tanks near Cairo and standardise the armoured force.").all(&["force_review"]).not(&["egy_mixed"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Toward("USA", 5), R::Doctrine(Doctrine::Firepower)]).lean(8),
        focus("egy_mixed", ARM, "Several Arms Suppliers", "stack", 150, "Buy from Russia, France and others to avoid dependence on one country.").all(&["force_review"]).not(&["egy_one_tank"])
            .gives(&[R::Gain(E::Air, 7), R::Gain(E::Navy, 4), R::Toward("RUS", 5), R::Toward("FRA", 4), R::Toward("USA", -4)]).lean(4),
        focus("egy_pasta", ARM, "Military-Owned Companies", "factory", 120, "Let the army run factories and construction firms, at the expense of private business.").any(&["egy_one_tank", "egy_mixed"]).not(&["egy_only_soldiers"])
            .gives(&[R::Gain(E::Cash, 35), R::Loyalty(9), R::Group(G::Security, 7), R::Group(G::Business, -7), R::Factory(Good::Consumer)]).lean(6),
        focus("egy_only_soldiers", ARM, "A Professional Army", "target", 140, "Withdraw the army from business and concentrate on training and readiness.").any(&["egy_one_tank", "egy_mixed"]).not(&["egy_pasta"])
            .gives(&[R::Tech("professional_core"), R::Gain(E::Readiness, 9), R::Loyalty(-6), R::Group(G::Business, 5)]).lean(2),
        focus("egy_sinai", ARM, "Develop the Sinai", "mountains", 150, "Build roads, wells and jobs in the peninsula within the limits of the peace treaty.").all(&["joint_command"])
            .gives(&[R::Commander, R::Unrest(-5), R::Heat(F::Levant, -5), R::Service(B::HumanSources, 6), R::Gain(E::Cash, -15)]).lean(10),
        focus("egy_two_seas", ARM, "A Two-Sea Navy", "anchor", 160, "Strengthen the fleet in the Mediterranean and the Red Sea.").all(&["joint_command"])
            .gives(&[R::Gain(E::Navy, 10), R::Heat(F::Horn, -5), R::Region("africa", 2)]).lean(6),
    ],
    spirits: &[
        spirit("egy_emergency", "State of Emergency", "warning", "Police may detain people without charge and break up gatherings, which weighs on public life.", &[(E::Covert, 5), (E::PublicMood, -1), (E::EnvoyEffect, -4)], End::Open).opening(),
        spirit("egy_peg", "The Dollar Peg", "coins", "Holding the exchange rate drains reserves and slows the economy.", &[(E::Income, -7)], End::Open).opening(),
        spirit("egy_corridor", "Oversized Civil Service", "users_three", "Too many graduates share state posts with little work to do.", &[(E::Production, -2), (E::Income, -4)], End::Open).opening(),
    ],
    letters: &[
        letter("egy_cafe", "Death in Police Custody", "A young man has died after two policemen took him from an internet café. His family has published photographs that show severe injuries. Hundreds of thousands of people are sharing them and demanding a trial.", &[
            ("Put the two officers on trial", &[R::Legitimacy(8), R::Group(G::Security, -8), R::Unrest(-6)]),
            ("Call it an accident", &[R::Unrest(12), R::Legitimacy(-9), R::Group(G::Security, 5)]),
        ]),
        letter("egy_black_rate", "The Black Market Rate", "Banks sell dollars at the official rate but have none left. Street dealers charge far more, and importers now buy from them. The gap grows wider every week, and the central bank asks for a decision.", &[
            ("Move the official rate", &[R::EndSpirit("egy_peg"), R::Gain(E::Income, 7), R::Gain(E::Approval, -6)]),
            ("Arrest the street dealers", &[R::Gain(E::Income, -6), R::Group(G::Security, 4), R::Gain(E::Cash, -15)]),
        ]),
        letter("egy_toshka", "Few Settlers at Toshka", "The pumps at Toshka work and water has reached the first fields. However, only a few hundred settlers have arrived, far fewer than planned. The ministry must decide who should farm the new land.", &[
            ("Lease it to Gulf investors", &[R::Gain(E::Cash, 35), R::Toward("SAU", 6), R::Group(G::Farmers, -6)]),
            ("Give plots to young graduates", &[R::Gain(E::Cash, -30), R::Gain(E::FoodCapacity, 4), R::Unrest(-5), R::Group(G::Farmers, 4)]),
        ]),
        letter("egy_pipeline", "The Gas Export Contract", "The opposition has published the price at which gas is sold to a neighbouring country. It is lower than what Egyptian bakers pay. The contract runs for fifteen years and was arranged by a friend of the president's family.", &[
            ("Publish and renegotiate it", &[R::Legitimacy(7), R::Group(G::Business, -6), R::Gain(E::Income, 5), R::Toward("USA", -4)]),
            ("Stand by the contract", &[R::Unrest(6), R::Legitimacy(-5), R::Toward("USA", 4), R::Gain(E::Cash, 15)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("egy_square", STA, "Transfer of Power", "fist", 60, "Accept the demands of mass protests, end one-man rule and call open elections.").all(&["listening_posts"]).open(&[C::Unelected]).not(&["egy_clear"]).needs(&[C::UnrestAbove(45)])
            .gives(&[R::Law(S::PresidentialRule), R::Loyalty(-12), R::Unrest(-12), R::World(6), R::Legitimacy(10)]).lean(-2),
        focus("egy_clear", STA, "Clear the Squares", "barricade", 50, "End mass protests by force and restrict gatherings, at heavy cost to legitimacy.").all(&["listening_posts"]).open(&[C::Unelected]).not(&["egy_square"]).needs(&[C::UnrestAbove(45)])
            .gives(&[R::Loyalty(8), R::Legitimacy(-10), R::World(-7), R::Group(G::Security, 8), R::Spirit("egy_silence")]).lean(4),
        focus("egy_second_lane", ECO, "Widen the Suez Canal", "boat", 200, "Dig a second lane so that ships can pass in both directions at the same time.").all(&["egy_toll"]).needs(&[C::Finished(18)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Cash, -40), R::Gain(E::Prestige, 5), R::Tech("automated_ports")]).lean(10),
        focus("egy_new_capital", ECO, "A New Capital City", "buildings", 210, "Build a new seat of government in the desert, at great cost to the budget.").any(&["egy_governors", "egy_south"]).not(&["egy_old_capital"]).needs(&[C::Finished(19)])
            .gives(&[R::Tech("modular_construction"), R::Gain(E::Cash, -55), R::Loyalty(7), R::Gain(E::Prestige, 6), R::Group(G::Business, 6), R::Legitimacy(-3)]).lean(2),
        focus("egy_old_capital", ECO, "Renew Cairo", "hammer", 180, "Invest in housing and transport in the existing capital instead of building a new one.").any(&["egy_governors", "egy_south"]).not(&["egy_new_capital"]).needs(&[C::Finished(19)])
            .gives(&[R::Law(S::PublicHousing), R::Unrest(-8), R::Gain(E::Cash, -30), R::Group(G::Labour, 5)]).lean(6),
        focus("egy_mirrors", ECO, "Solar Park at Aswan", "lightning", 170, "Build a large solar power station in the southern desert.").any(&["egy_gas", "egy_1", "egy_old_fields"]).needs(&[C::Finished(21)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 11), R::Gain(E::Income, 4)]).lean(10),
        focus("egy_dam_deal", WOR, "Agreement on the Blue Nile", "handshake", 160, "Most of the Nile water that reaches Egypt rises in Ethiopia. Offer Ethiopia support for dams there in return for an agreed timetable for filling them.").any(&["egy_ten", "egy_share"]).not(&["egy_dam_threat"]).needs(&[C::Finished(13)])
            .gives(&[R::Foothold("ETH", 12), R::Foothold("SDN", 7), R::World(5), R::Tech("climate_proof_harvests"), R::Loyalty(-4)]).lean(6),
        focus("egy_dam_threat", WOR, "Warnings over the Nile", "megaphone", 70, "Threaten military action against upstream dam projects, raising tension in the region.").any(&["egy_ten", "egy_share"]).not(&["egy_dam_deal"]).needs(&[C::Finished(13)])
            .gives(&[R::Heat(F::Horn, 12), R::Loyalty(8), R::Foothold("ETH", -12), R::Gain(E::Air, 6), R::World(-4)]).lean(-4),
        focus("egy_museum", SOC, "A New Museum at Giza", "bank", 180, "Move the treasures of the pharaohs into a modern museum to attract visitors.").all(&["egy_reef"]).needs(&[C::Finished(24)])
            .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 7), R::Region("europe", 2), R::Region("east_asia", 2)]).lean(8),
    ],
    spirits: &[
        spirit("egy_silence", "Restricted Public Life", "eye_slash", "Surveillance and arrests have silenced open debate in the cities.", &[(E::Covert, 6), (E::PublicMood, -1), (E::Research, -2)], End::Years(8)),
    ],
    letters: &[],
};
