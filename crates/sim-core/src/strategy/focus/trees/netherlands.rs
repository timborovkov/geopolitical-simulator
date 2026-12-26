//! The Netherlands. Background: full employment and wage agreements between unions and
//! employers, many people on disability benefit, a constitution whose change towards
//! referendums had just failed, high water on the rivers in recent memory, a freight
//! railway to Germany under construction and an open inquiry into Srebrenica.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "NLD",
    motto: "A trading nation between consensus and choice",
    limbs: ["Ports and Trade", "Work and Integration", "The Hague", "Europe and the World", "The Armed Forces"],
    trunk: [
        local("Surplus for Debt Reduction", "Use the first budget surplus in decades to pay down public debt.", &[]),
        local("Groningen Gas Reserve", "Produce less from the great field in the north and use small fields first.", &[]),
        local("Greenhouse Horticulture", "Cut energy use and chemicals in greenhouses and keep export markets.", &[R::Tech("precision_farming")]),
        local("Rotterdam Trade Mission", "Win cargo and customers for Europe's largest port.", &[]),
        local("Public Access to Documents", "Ministries publish advice and costs before a decision is taken.", &[]),
        local("Inspectorate Reform", "Give inspectors clear duties for safety, health and the environment.", &[]),
        local("Wassenaar Wage Dialogue", "Unions and employers keep pay moderate in return for shorter hours.", &[R::Group(G::Labour, 3)]),
        local("Development Diplomacy", "Post aid specialists to embassies in the poorest partner countries.", &[]),
        local("Conferences in The Hague", "Host courts and conferences on international law.", &[R::Gain(E::Prestige, 2)]),
        local("Signals Station Upgrade", "Renew satellite and radio reception for the intelligence services.", &[]),
        local("Defence White Paper", "Decide which tasks the smaller forces should keep.", &[]),
        local("German-Dutch Corps Staff", "Plan and train together with German units under one staff.", &[R::Toward("DEU", 4)]),
    ],
    late: LATE,
    own: &[
        focus("nld_3", ECO, "Distribution Hub", "package", 150, "Connect port, airport and rail so that goods for Europe pass through the country.").all(&["growth_compact"])
            .gives(&[R::Tech("container_logistics"), R::Gain(E::Income, 7), R::Group(G::Business, 4)]).lean(12),
        focus("nld_expand", ECO, "Port and Airport Expansion", "boat", 180, "Add land in the sea for the port and a runway for the airport.").all(&["nld_3"]).not(&["nld_green"])
            .gives(&[R::Project("great_port"), R::Gain(E::Income, 9), R::Group(G::Civic, -6), R::Gain(E::Cash, -35)]).lean(2),
        focus("nld_green", ECO, "Limits to Growth in Transport", "leaf", 150, "Charge for road use and noise and move freight to rail and barge.").all(&["nld_3"]).not(&["nld_expand"])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Income, 4), R::Gain(E::PublicMood, 1), R::Group(G::Business, -6)]),
        focus("nld_knowledge", ECO, "Technology Institutes", "flask", 160, "Finance research shared by universities and firms in chips, food and materials.").any(&["nld_expand", "nld_green"])
            .gives(&[R::Tech("research_parks"), R::Gain(E::Research, 4), R::Gain(E::Cash, -20)]).lean(6),
        focus("nld_market_power", ECO, "Open Power Market", "lightning", 140, "Let customers choose their supplier and sell shares in the energy firms.").all(&["energy_security"]).not(&["nld_public_power"])
            .gives(&[R::Law(S::PrivateEnergy), R::Gain(E::Cash, 30), R::Gain(E::Income, 4), R::Group(G::Labour, -5)]).lean(2),
        focus("nld_public_power", ECO, "Public Energy Companies", "plant", 150, "Keep grids and plants with provinces and cities, and invest in wind at sea.").all(&["energy_security"]).not(&["nld_market_power"])
            .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 6), R::Group(G::Labour, 4), R::Gain(E::Cash, -20)]),
        mission("nld_debt_free", ECO, "Low Public Debt", "coins", "Bring public debt below forty per cent of output.").all(&["nld_knowledge"])
            .needs(&[C::DebtBelow(40)]).gives(&[R::Gain(E::Income, 9), R::Legitimacy(4)]),

        focus("nld_disability", SOC, "Disability Benefit Reform", "aid", 150, "Test again who can work, and make employers share the cost of illness.").all(&["social_contract"])
            .gives(&[R::EndSpirit("nld_benefits"), R::Gain(E::Income, 6), R::Gain(E::Approval, -4), R::Group(G::Labour, -4)]).lean(10),
        focus("nld_courses", SOC, "Integration Courses", "student", 140, "Pay for language lessons and work placements for newcomers.").all(&["nld_disability"]).not(&["nld_strict"])
            .gives(&[R::Unrest(-5), R::Group(G::Civic, 5), R::Gain(E::Production, 1), R::Gain(E::Cash, -20)]).lean(4),
        focus("nld_strict", SOC, "Stricter Admission", "door_open", 120, "Shorten asylum procedures and set conditions for family reunion.").all(&["nld_disability"]).not(&["nld_courses"])
            .gives(&[R::Law(S::SkilledEntry), R::Party(8), R::Group(G::Civic, -6), R::Unrest(4), R::World(-2)]),
        focus("nld_care", SOC, "Shorter Hospital Queues", "first_aid", 160, "Pay hospitals for patients treated instead of fixed yearly budgets.").any(&["nld_courses", "nld_strict"])
            .gives(&[R::Law(S::HealthFunds), R::Gain(E::Approval, 5), R::Gain(E::Income, -4)]).lean(4),
        focus("nld_river_room", SOC, "Room for the Rivers", "waves", 170, "Move dikes back so that high water can spread over fields.").all(&["harvest_guarantee"]).not(&["nld_dikes"])
            .gives(&[R::Gain(E::Administration, 4), R::Group(G::Farmers, -5), R::Group(G::Civic, 5), R::Gain(E::Prestige, 3)]).lean(2),
        focus("nld_dikes", SOC, "Higher Dikes", "barricade", 150, "Raise and widen the river dikes and keep the farmland behind them.").all(&["harvest_guarantee"]).not(&["nld_river_room"])
            .gives(&[R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, 6), R::Group(G::Civic, -4), R::Gain(E::Cash, -20)]),

        focus("nld_1", STA, "Democratic Renewal", "megaphone", 130, "Open the debate on how voters can influence decisions between elections.").all(&["open_government"])
            .gives(&[R::Legitimacy(4), R::Group(G::Civic, 4)]).lean(12),
        focus("nld_referendum", STA, "Binding Referendum", "check_circle", 190, "Amend the constitution so that voters can reject an act of parliament.").all(&["nld_1"]).not(&["nld_districts", "nld_consensus"]).open(&[C::Elected])
            .gives(&[R::Legitimacy(9), R::Gain(E::Approval, 4), R::Gain(E::LegislativeSupport, -8), R::Letter("nld_petition", 700)]),
        focus("nld_districts", STA, "Elected Premier and Districts", "map_pin", 200, "Elect the premier directly and members of parliament by district.").all(&["nld_1"]).not(&["nld_referendum", "nld_consensus"]).open(&[C::Elected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Law(S::OpenBallot), R::Gain(E::Administration, 4), R::Wing(Wing::Reform, 6)]),
        focus("nld_consensus", STA, "Government by Consultation", "handshake", 130, "Keep proportional elections and seek agreement with councils and unions.").all(&["nld_1"]).not(&["nld_referendum", "nld_districts"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Gain(E::InfluenceGain, 5), R::Party(-6), R::Group(G::CivilService, 5)]).lean(6),
        focus("nld_mayors", STA, "Elected Mayors", "buildings", 150, "Let residents elect the mayors whom the crown appoints today.").any(&["nld_referendum", "nld_districts", "nld_consensus"]).open(&[C::Elected])
            .gives(&[R::Law(S::ElectedCouncils), R::Legitimacy(4), R::Group(G::CivilService, -4), R::Unrest(-3)]),
        focus("nld_islands", STA, "Status of the Antilles", "sailboat", 140, "Offer each Caribbean island its own tie to the Kingdom and debt relief.").all(&["civil_service"])
            .gives(&[R::Legitimacy(4), R::Region("caribbean", 6), R::Gain(E::Cash, -15), R::Gain(E::Administration, 2)]).lean(2),
        focus("nld_emergency", STA, "Rule Without Parliament", "siren", 110, "Suspend the States General and govern through officials and police.").open(&[C::Unelected])
            .gives(&[R::Spirit("nld_silence"), R::Loyalty(7), R::World(-8), R::Unrest(7)]).lean(-10),
        focus("nld_states_general", STA, "Recall of the States General", "calendar", 140, "Restore parliament and hold free proportional elections.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("nld_2", WOR, "Law Between Nations", "gavel", 140, "Support international courts with money, buildings and police.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Prestige, 5), R::World(3), R::Gain(E::EnvoyEffect, 5)]).lean(12),
        focus("nld_union", WOR, "Deeper European Union", "users_three", 160, "Accept majority votes on taxes, justice and foreign policy.").all(&["nld_2"]).not(&["nld_market_only"])
            .gives(&[R::Cohesion(6), R::Toward("DEU", 7), R::Toward("BEL", 6), R::Toward("GBR", -4), R::Party(-4)]).lean(2),
        focus("nld_market_only", WOR, "Union of Trading States", "storefront", 140, "Limit common spending and keep the Union to market and currency.").all(&["nld_2"]).not(&["nld_union"])
            .gives(&[R::Gain(E::Income, 7), R::Toward("GBR", 7), R::Toward("FRA", -5), R::Cohesion(-3), R::Party(5)]),
        focus("nld_aid", WOR, "Aid Above the UN Target", "hand_heart", 140, "Keep aid above 0.7 per cent of output and tie it to good government.").all(&["summit_circuit"])
            .gives(&[R::Region("africa", 5), R::Region("southeast_asia", 3), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -30)]).lean(4),
        focus("nld_surinam", WOR, "New Talks with Suriname", "chats", 130, "Resume cooperation with the former colony under agreed conditions.").any(&["nld_union", "nld_market_only"])
            .gives(&[R::Toward("SUR", 14), R::Region("caribbean", 3), R::Gain(E::Prestige, 2)]),
        mission("nld_host", WOR, "Host of International Law", "scales", "Reach prestige of forty-five while world tension is below thirty-five.").all(&["nld_2"])
            .needs(&[C::Prestige(45), C::TensionBelow(35)]).gives(&[R::Gain(E::InfluenceGain, 7), R::Gain(E::EnvoySlots, 1)]),

        focus("nld_inquiry", ARM, "Lessons of Srebrenica", "file_text", 140, "Give the inquiry every record and state who failed the people of the enclave.").all(&["force_review"])
            .gives(&[R::EndSpirit("nld_enclave"), R::Legitimacy(5), R::Toward("BIH", 8), R::Group(G::Security, -5)]).lean(10),
        focus("nld_missions", ARM, "Robust Peacekeeping", "peace", 150, "Send troops only with a clear mandate, heavy weapons and a way out.").all(&["nld_inquiry"]).not(&["nld_home"])
            .gives(&[R::Commander, R::Gain(E::Combat, 6), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -15)]).lean(4),
        focus("nld_home", ARM, "Territorial Defence First", "shield", 130, "Keep the forces for alliance territory and end distant missions.").all(&["nld_inquiry"]).not(&["nld_missions"])
            .gives(&[R::Gain(E::Readiness, 8), R::Gain(E::Procurement, 7), R::Gain(E::Prestige, -4), R::Cohesion(2)]),
        focus("nld_fighter", ARM, "Successor to the F-16", "airplane", 190, "Choose a new fighter and win work on it for Dutch industry.").any(&["nld_missions", "nld_home"])
            .gives(&[R::Gain(E::Air, 11), R::Toward("USA", 5), R::Factory(Good::Arms), R::Gain(E::Cash, -40)]),
    ],
    spirits: &[
        spirit("nld_benefits", "Many on Disability Benefit", "aid", "Hundreds of thousands of people below pension age receive disability benefit.", &[(E::Income, -6)], End::Open).opening(),
        spirit("nld_enclave", "Unanswered Questions", "file_text", "An inquiry is examining how the enclave of Srebrenica fell under Dutch protection in 1995.", &[(E::EnvoyEffect, -4), (E::Combat, -2)], End::Open).opening(),
        spirit("nld_silence", "Suspended Constitution", "lock", "Newspapers print only official news, and meetings need a permit.", &[(E::Covert, 9), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("nld_petition", "First Referendum Petition", "Enough signatures have been collected for a vote against a road charge that parliament has already passed.", &[
            ("Hold the vote", &[R::Legitimacy(6), R::Gain(E::Cash, -15), R::Gain(E::LegislativeSupport, -4)]),
            ("Withdraw the charge", &[R::Gain(E::Approval, 4), R::Gain(E::Income, -4), R::Legitimacy(-3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("nld_chips", ECO, "Precision Machinery Cluster", "cpu", 190, "Train technicians and extend credit around the makers of chip machines.").all(&["nld_knowledge"]).needs(&[C::Finished(16)])
            .gives(&[R::Factory(Good::Machinery), R::Tech("precision_engineering"), R::Gain(E::Research, 3)]).lean(6),
        focus("nld_gas_end", ECO, "Life After Natural Gas", "gas_pump", 180, "Set a date for closing the northern field and insulate homes in its place.").any(&["nld_market_power", "nld_public_power"]).needs(&[C::Finished(20)])
            .gives(&[R::Law(S::GreenTransition), R::Gain(E::Income, -6), R::Legitimacy(6), R::Gain(E::EnergyCapacity, 5)]),
        focus("nld_pension_later", SOC, "Later State Pension", "hourglass", 160, "Raise the pension age with life expectancy, against union protest.").all(&["nld_care"]).not(&["nld_pension_funds"]).needs(&[C::Finished(15)])
            .gives(&[R::Law(S::LaterPension), R::Gain(E::Income, 9), R::Gain(E::Approval, -5), R::Group(G::Labour, -6)]),
        focus("nld_pension_funds", SOC, "Stronger Pension Funds", "vault", 160, "Raise contributions and reserves so that the pension age can stay.").all(&["nld_care"]).not(&["nld_pension_later"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, -4), R::Group(G::Labour, 5), R::Gain(E::Cash, 15)]).lean(2),
        focus("nld_randstad", STA, "One Authority for the West", "tree_structure", 170, "Merge the planning of the four large cities and their provinces.").any(&["nld_mayors", "nld_islands"]).needs(&[C::Finished(17)])
            .gives(&[R::Gain(E::Administration, 7), R::Gain(E::Income, 4), R::Unrest(3)]),
        focus("nld_digital", STA, "Digital Government Services", "device_mobile", 160, "One secure login gives access to tax, health and local services.").any(&["civil_service", "nld_mayors"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Law(S::DataRights)]).lean(6),
        focus("nld_delta_export", WOR, "Delta Engineering Abroad", "waves", 170, "Offer flood protection to low-lying countries as aid and as business.").all(&["nld_aid"]).needs(&[C::Finished(16)])
            .gives(&[R::Toward("BGD", 10), R::Toward("VNM", 8), R::Toward("IDN", 6), R::Gain(E::Income, 5)]).lean(4),
        focus("nld_shared_fleet", ARM, "Navy Shared with Belgium", "anchor", 170, "Run one headquarters, one school and one supply service for two navies.").any(&["nld_missions", "nld_home"]).needs(&[C::Finished(18), C::Friend("BEL", 30)])
            .gives(&[R::Gain(E::Navy, 8), R::Gain(E::Procurement, 6), R::Toward("BEL", 6)]),
    ],
    spirits: &[],
    letters: &[],
};
