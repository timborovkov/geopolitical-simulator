//! Germany. Background: ten years after reunification, strong exports, slow growth, high
//! unemployment in the east, a new capital, and deep caution about using force.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "DEU",
    motto: "A trading power that rebuilds from within",
    limbs: ["Industry and Energy", "Society and Reunification", "The Basic Law", "Europe and the World", "The Bundeswehr"],
    trunk: [
        local("Alliance for Jobs", "Bring employers, unions and ministers together to agree on wages, training and new jobs.", &[]),
        local("Diversified Energy Imports", "Widen gas and electricity imports and add underground storage to protect supply.", &[]),
        local("Livestock and Feed Standards", "Set stricter rules for animal feed and housing to rebuild trust in German food.", &[R::Group(G::Farmers, 4), R::Group(G::Civic, 4)]),
        local("Machinery Export Drive", "Support machine builders abroad with export credit and trade fairs.", &[R::Factory(Good::Machinery)]),
        local("Open Bundestag", "Open parliamentary sittings and records to the public in the renovated Reichstag building.", &[]),
        local("Shorter Official Forms", "Shorten official forms and approval procedures for citizens and firms.", &[]),
        local("Social Partnership", "Give unions and employers a regular voice in decisions on work and social insurance.", &[R::Group(G::Labour, 4), R::Group(G::Business, 3)]),
        local("Government Move to Berlin", "Complete the move of ministries and embassies from Bonn to the capital.", &[]),
        local("Reliable Partner Policy", "Build influence through steady multilateral diplomacy and close work with France.", &[R::Toward("FRA", 5)]),
        local("Secret Service Reform", "Modernise the Federal Intelligence Service within strict legal limits.", &[]),
        local("Parliament and Deployments", "Confirm that every foreign deployment of the armed forces needs a vote in the Bundestag.", &[R::Legitimacy(2)]),
        local("Deployable Brigades", "Reorganise units built for territorial defence so that they can serve on missions abroad.", &[]),
    ],
    late: super::late::DEU,
    own: &[
        focus("deu_1", ECO, "Labour Market Reform", "factory", 160, "Shorten benefits and tighten job-search rules to raise employment, at the cost of union anger.").all(&["growth_compact"]).not(&["deu_solidarity"])
            .gives(&[R::Law(S::WorkTested), R::Spirit("deu_jobs"), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, -9), R::Letter("deu_monday", 120)]).lean(10),
        focus("deu_solidarity", ECO, "Social Insurance Guarantee", "hand_heart", 150, "Protect benefits and spend through the downturn, paid for from the federal budget.").all(&["growth_compact"]).not(&["deu_1"])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::Cash, -40), R::Gain(E::PublicMood, 2), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, 7)]),
        focus("deu_hidden", ECO, "Mid-Sized Exporters", "gear", 140, "Help specialised medium-sized firms expand production and enter new markets.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Chemicals), R::Tech("computer_aided_design")]).lean(6),
        focus("deu_2", ECO, "Energy Transition", "lightning", 180, "Subsidise wind power and grid expansion to replace fossil fuels, despite objections from industry.").all(&["energy_security"]).not(&["deu_pipeline"])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 6), R::Group(G::Civic, 7), R::Group(G::Business, -4)]).lean(6),
        focus("deu_pipeline", ECO, "Baltic Gas Pipeline", "drop", 160, "Build a direct gas link with Russia for cheaper supply, accepting dependence and unease in Europe.").all(&["energy_security"]).not(&["deu_2"])
            .gives(&[R::Treaty("RUS", D::Investment, D::Energy), R::Spirit("deu_cheap_gas"), R::Toward("RUS", 8), R::Region("europe", -3)]),
        focus("deu_storage", ECO, "National Power Storage", "lightning", 190, "Build large batteries and a stronger grid to balance changing wind and solar output.").any(&["deu_2", "deu_pipeline"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("grid_batteries"), R::Project("power_spine"), R::Gain(E::EnergyCapacity, 6)]),
        focus("deu_factory_four", ECO, "Networked Factories", "robot", 200, "Connect machines, suppliers and logistics to automate the machinery industry.").all(&["deu_hidden"]).needs(&[C::Finished(15)])
            .gives(&[R::Tech("industrial_robotics"), R::Method(Good::Machinery, PlantMethod::Automated), R::Gain(E::Production, 2)]),
        mission("deu_surplus", ECO, "Lasting Trade Surplus", "receipt", "Sell more machines and vehicles than you buy, with debt below two thirds of output.").all(&["deu_hidden"])
            .needs(&[C::Exports(Good::Machinery), C::Exports(Good::Vehicles), C::DebtBelow(66)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
        focus("deu_blossoming", SOC, "Eastern Investment", "plant", 160, "Attract new industry to the eastern states, where unemployment has remained high since reunification.").all(&["social_contract"])
            .gives(&[R::Factory(Good::Electronics), R::Unrest(-5), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20)]).lean(8),
        focus("deu_new_germans", SOC, "Citizenship Reform", "key", 120, "Open naturalisation and work migration to long-term residents and their children.").all(&["social_contract"]).not(&["deu_leitkultur"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 7), R::Group(G::Civic, 5), R::Group(G::Faith, -5)]).lean(4),
        focus("deu_leitkultur", SOC, "Integration Requirements", "house", 110, "Tie immigration to skills, language and civic knowledge, as conservatives demand.").all(&["social_contract"]).not(&["deu_new_germans"])
            .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Civic, -6), R::Party(6)]),
        focus("deu_schools", SOC, "Education Reform", "student", 140, "Raise teaching standards and widen access to higher education after poor test results.").any(&["deu_new_germans", "deu_leitkultur", "deu_blossoming"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3)]),
        focus("deu_grey", SOC, "Ageing Workforce Plan", "heart", 190, "Support older workers and invest in care technology as the workforce shrinks.").all(&["deu_schools"]).needs(&[C::Finished(19)])
            .gives(&[R::Tech("care_robotics"), R::Gain(E::Income, 6), R::Gain(E::PublicMood, 1)]),
        focus("deu_grand_coalition", STA, "Grand Coalition", "handshake", 110, "Join the two largest parties in one government with a broad majority in parliament.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_clear_colours"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::Centre, 7), R::Legitimacy(3)]),
        focus("deu_clear_colours", STA, "Clear Party Alternatives", "flag", 90, "Sharpen the governing party's programme to win voters, giving up easy cross-party support.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_grand_coalition"])
            .gives(&[R::Party(14), R::Wing(Wing::Reform, 5), R::Gain(E::LegislativeSupport, -4)]),
        focus("deu_states", STA, "Federalism Reform", "map", 140, "Separate the powers and finances of the federal government and the sixteen states.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 5)]),
        focus("deu_brake", STA, "Debt Brake", "vault", 130, "Write strict limits on new borrowing into the constitution, against the wishes of the unions.").any(&["deu_grand_coalition", "deu_states"]).needs(&[C::Any(&[C::DebtAbove(65), C::PriceCrash])])
            .gives(&[R::Spirit("deu_black_zero"), R::Group(G::Labour, -4)]),
        focus("deu_dark_hour", STA, "Suspension of the Basic Law", "siren", 60, "Suspend constitutional rights to secure emergency rule, at a heavy cost to Germany's standing.").open(&[C::Unelected])
            .gives(&[R::Spirit("deu_drawer"), R::World(-10), R::Unrest(-5), R::Infamy(5)]).lean(-10),
        focus("deu_never_again", STA, "Return to the Basic Law", "scales", 90, "Restore constitutional rights and parliamentary government.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Gain(E::Approval, 8), R::Gain(E::Prestige, 5)]).lean(20),
        focus("deu_3", WOR, "Heart of Europe", "flag", 140, "Strengthen ties with neighbours and allies to make Germany the centre of European cooperation.").all(&["foreign_service"])
            .gives(&[R::Cohesion(10), R::Region("europe", 4), R::Gain(E::Income, 6)]).lean(12),
        focus("deu_union", WOR, "Deeper European Union", "arrows_merge", 180, "Work with France towards closer economic union, accepting shared financial risks.").all(&["deu_3"]).not(&["deu_paymaster"]).open(&[C::Org(OrgField::Economic)])
            .gives(&[R::Spirit("deu_union"), R::Toward("FRA", 10), R::Letter("deu_bailout", 2600)]).lean(5),
        focus("deu_paymaster", WOR, "Limits on EU Contributions", "hand_coins", 130, "Reduce German payments to common budgets, at the cost of goodwill among allies.").all(&["deu_3"]).not(&["deu_union"])
            .gives(&[R::Gain(E::Income, 12), R::Cohesion(-8), R::Toward("FRA", -8), R::Gain(E::Approval, 3)]),
        focus("deu_east", WOR, "Eastern Partnership", "door_open", 150, "Expand trade and political ties with Poland, the Czech Republic and their neighbours.").any(&["deu_union", "deu_paymaster"])
            .gives(&[R::Region("europe", 5), R::Foothold("POL", 12), R::Foothold("CZE", 12)]),
        mission("deu_neighbours", WOR, "European Sphere", "users_four", "Hold five European states in the sphere.").all(&["deu_east"])
            .needs(&[C::Region("europe", 5)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Factory(Good::Vehicles)]),
        focus("deu_ostpolitik", WOR, "Change through Trade", "handshake", 140, "Offer trade agreements to Russia, China and India to build influence through commerce.").all(&["summit_circuit"])
            .gives(&[R::Offer("RUS", Pact::Trade), R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade)]).lean(5),
        focus("deu_council", WOR, "Security Council Seat Bid", "bank", 180, "Campaign with Japan and India for a permanent seat on the UN Security Council.").all(&["deu_ostpolitik"])
            .needs(&[C::Prestige(45), C::InfamyBelow(15)]).gives(&[R::Gain(E::Prestige, 5), R::Gain(E::InfluenceGain, 5), R::Toward("JPN", 6), R::Toward("IND", 6)]),
        focus("deu_civil_power", ARM, "Civilian Power", "dove", 120, "Favour mediation, reconstruction and police missions, above all in the Balkans.").all(&["force_review"]).not(&["deu_turning"])
            .gives(&[R::Gain(E::EnvoyEffect, 10), R::Talks(F::Balkans, 14), R::Gain(E::Prestige, 4), R::Heat(F::Balkans, -10)]).lean(14),
        focus("deu_turning", ARM, "Rearmament Programme", "shield_star", 180, "Fund a rapid expansion of the army, air force and arms industry in response to new threats.").all(&["force_review"]).not(&["deu_civil_power"])
            .needs(&[C::Any(&[C::TensionAbove(45), C::Hot(F::Balkans, 60), C::Finished(18)])]).gives(&[R::Gain(E::Army, 12), R::Gain(E::Air, 8), R::Factory(Good::Arms), R::Group(G::Civic, -6), R::Gain(E::Cash, -40)]),
        focus("deu_citizens", ARM, "Citizens in Uniform", "users", 110, "Build a professional volunteer force trained in law, conscience and individual responsibility.").any(&["deu_civil_power", "deu_turning", "joint_command"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Readiness, 8), R::Commander]),
        focus("deu_shield_europe", ARM, "European Missile Defence", "shield_chevron", 200, "Build a layered air and missile defence for Germany and its allies.").any(&["deu_citizens", "deu_turning"]).needs(&[C::Finished(23), C::Allies(2)])
            .gives(&[R::Tech("missile_defence"), R::Doctrine(Doctrine::Depth), R::Cohesion(8)]),
    ],
    spirits: &[
        spirit("deu_sick_man", "Structural Unemployment", "first_aid", "Four million people are looking for work.", &[(E::Income, -8), (E::PublicMood, -1)], End::Open).opening(),
        spirit("deu_jobs", "Employment Growth", "suitcase", "More people are in work, though many of the new jobs are poorly paid.", &[(E::Income, 14), (E::PublicMood, -1)], End::Years(12)),
        spirit("deu_cheap_gas", "Low-Cost Russian Gas", "gas_pump", "Cheap pipeline gas supports industry while relations with Russia remain good.", &[(E::Income, 10), (E::Production, 2)], End::While(C::Friend("RUS", 0))),
        spirit("deu_black_zero", "Balanced Budget Rule", "vault", "Strict budgets strengthen the public finances but hold back investment.", &[(E::Income, 10), (E::Production, -1)], End::Years(10)),
        spirit("deu_drawer", "Emergency Rule", "lock", "Suspended rights and wide surveillance weigh on public life.", &[(E::Covert, 12), (E::PublicMood, -2), (E::InfluenceGain, -5)], End::Rule),
        spirit("deu_union", "European Economic Union", "flag", "Closer economic integration makes trade across borders easier.", &[(E::Income, 8), (E::InfluenceGain, 4)], End::While(C::Org(OrgField::Economic))),
    ],
    letters: &[
        letter("deu_monday", "Monday Demonstrations", "Weekly marches against the benefit reforms are growing in the eastern states.", &[
            ("Soften the reforms", &[R::Unrest(-5), R::Gain(E::Income, -4), R::Party(6)]),
            ("Defend the reforms unchanged", &[R::Unrest(5), R::Party(-12)]),
        ]),
        letter("deu_bailout", "Partner State Debt Crisis", "A southern partner can no longer finance its pensions and has asked Berlin for help.", &[
            ("Lend, with reform conditions", &[R::Gain(E::Cash, -45), R::Cohesion(10), R::Region("europe", 3), R::Party(-8)]),
            ("Refuse a bailout", &[R::Cohesion(-12), R::Region("europe", -3), R::Party(8)]),
        ]),
    ],
};
