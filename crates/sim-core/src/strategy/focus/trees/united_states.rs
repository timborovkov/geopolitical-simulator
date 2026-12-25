//! United States. Background: the largest economy, a budget in surplus after a long boom,
//! an overheated technology market, unmatched reach abroad and a sharply divided electorate.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "USA",
    motto: "The leading power, divided at home",
    limbs: ["The Economy", "American Society", "The Capitol", "Alliances and Diplomacy", "The Pentagon"],
    trunk: [
        local("Budget Surplus Plan", "Decide how the budget surplus should be shared between taxes, debt and investment.", &[]),
        local("National Fuel Security", "Expand domestic energy supply to meet demand from homes, industry and transport.", &[]),
        local("Farm Bill", "Renew support for grain farmers and strengthen food production.", &[R::Group(G::Farmers, 6)]),
        local("High-Technology Exports", "Open foreign markets for American electronics, aircraft and software.", &[R::Factory(Good::Electronics)]),
        local("Open Meetings Rules", "Publish records and require public meetings to improve trust in government.", &[]),
        local("Federal Agency Reform", "Remove overlapping duties and simplify the work of federal agencies.", &[]),
        local("Household Costs Plan", "Focus on wages, school fees and medical costs for working families.", &[R::Group(G::Labour, 4)]),
        local("Foreign Service Expansion", "Open more diplomatic posts and train more staff in foreign languages.", &[]),
        local("Shuttle Diplomacy", "Send senior envoys between capitals to support talks in the Levant.", &[R::Talks(F::Levant, 8)]),
        local("Signals Intelligence", "Improve interception and hire analysts able to sort the growing volume of data.", &[R::Service(B::Analysis, 5)]),
        local("Quadrennial Defence Review", "Review forces, spending and readiness against future threats.", &[]),
        local("Joint Command Reform", "Improve cooperation and communications among the armed services.", &[R::Commander]),
    ],
    late: super::late::USA,
    own: &[
        focus("usa_1", ECO, "Digital Infrastructure", "cpu", 120, "Connect schools and homes to fast networks and encourage technology firms.").all(&["growth_compact"])
            .gives(&[R::Spirit("usa_new_economy"), R::Tech("broadband_networks")]).lean(12),
        focus("usa_tax_cut", ECO, "Broad Tax Cut", "receipt", 90, "Return the surplus through lower income tax, which benefits business most.").all(&["growth_compact"]).not(&["usa_lockbox"])
            .gives(&[R::Law(S::FlatTax), R::Gain(E::Approval, 4), R::Group(G::Business, 8), R::Group(G::Labour, -4)]),
        focus("usa_lockbox", ECO, "Debt Reduction", "vault", 110, "Use the surplus to repay federal debt, with little immediate reward from voters.").all(&["growth_compact"]).not(&["usa_tax_cut"])
            .gives(&[R::Law(S::ProgressiveTax), R::Gain(E::Income, 12), R::Gain(E::Approval, -1)]).lean(4),
        focus("usa_shale", ECO, "Shale Oil and Gas", "gas_pump", 180, "Expand horizontal drilling and hydraulic fracturing on private and federal land.").all(&["energy_security"]).not(&["usa_green_jobs"]).needs(&[C::Year(2005)])
            .gives(&[R::Tech("tight_rock_drilling"), R::Factory(Good::Gas), R::Factory(Good::Oil), R::Law(S::ExtractFirst)]),
        focus("usa_green_jobs", ECO, "Clean Energy Jobs", "leaf", 170, "Support wind, solar and battery production to create industrial jobs.").all(&["energy_security"]).not(&["usa_shale"]).needs(&[C::Year(2005)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 5), R::Group(G::Civic, 6)]),
        mission("usa_oil_seller", ECO, "Energy Independence", "fire", "Sell more oil or gas abroad than the country buys.").any(&["usa_shale", "usa_green_jobs"])
            .needs(&[C::Any(&[C::Exports(Good::Oil), C::Exports(Good::Gas)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 6)]),
        focus("usa_wall_street", ECO, "Financial Regulation", "gavel", 150, "Tighten supervision of banks and complex financial products, over industry objections.").any(&["usa_tax_cut", "usa_lockbox"]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::SocialMarket), R::Spirit("usa_rules"), R::Group(G::Business, -7)]),
        focus("usa_moonshot", ECO, "Return to the Moon", "rocket_launch", 220, "Fund reusable rockets and space infrastructure for a return to the Moon.").all(&["usa_1"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("reusable_rockets"), R::Project("space_station"), R::Gain(E::Prestige, 6)]),
        focus("usa_thinking_machines", ECO, "Artificial Intelligence Plan", "robot", 210, "Invest in machine learning, advanced chips and automated electronics plants.").all(&["usa_1"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("machine_learning"), R::Method(Good::Electronics, PlantMethod::Automated), R::Gain(E::Research, 4)]),
        focus("usa_health", SOC, "Public Health Insurance", "first_aid", 180, "Extend health cover to those without it, at high public cost and against business resistance.").all(&["social_contract"]).not(&["usa_own_feet"])
            .open(&[C::Elected]).gives(&[R::Law(S::SocialInsurance), R::Gain(E::PublicMood, 2), R::Group(G::Business, -6), R::Gain(E::Cash, -30)]),
        focus("usa_own_feet", SOC, "Work-Based Welfare", "user", 120, "Tie benefits to work requirements to reduce spending, at the risk of hardship.").all(&["social_contract"]).not(&["usa_health"])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::Income, 10), R::Group(G::Faith, 5), R::Unrest(3)]),
        focus("usa_borderland", SOC, "Border Enforcement", "barricade", 130, "Strengthen barriers and patrols on the southern border, straining ties with Latin America.").all(&["social_contract"]).not(&["usa_dream"])
            .gives(&[R::Law(S::ClosedBorders), R::Group(G::Security, 6), R::Region("latin_america", -3), R::Party(8)]),
        focus("usa_dream", SOC, "Path to Citizenship", "key", 140, "Offer legal status to undocumented residents and widen legal immigration.").all(&["social_contract"]).not(&["usa_borderland"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 8), R::Region("latin_america", 4), R::Group(G::Faith, -5)]),
        focus("usa_schools", SOC, "School Standards", "graduation", 130, "Link federal school funding to regular testing and better access to university.").any(&["usa_health", "usa_own_feet"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Tech("open_universities")]),
        focus("usa_heal", SOC, "National Reconciliation", "handshake", 200, "Support local dialogue and cooperation between the parties to reduce division.").any(&["usa_dream", "usa_borderland"]).needs(&[C::Year(2016)])
            .open(&[C::Elected]).gives(&[R::Spirit("usa_truce"), R::Unrest(-8), R::Legitimacy(6)]),
        focus("usa_campaign_money", STA, "Campaign Finance Reform", "hand_coins", 140, "Limit political donations and publish their sources.").all(&["open_government"])
            .open(&[C::Elected]).gives(&[R::Legitimacy(8), R::Law(S::OpenRecords), R::Group(G::Business, -4)]).lean(-4),
        focus("usa_homeland", STA, "Homeland Security Department", "shield_star", 110, "Combine domestic security agencies and widen their powers, over civil liberties objections.").all(&["civil_service"]).not(&["usa_liberties"])
            .gives(&[R::Law(S::Gendarmerie), R::Service(B::CounterIntelligence, 12), R::Group(G::Civic, -7), R::Group(G::Security, 7)]),
        focus("usa_liberties", STA, "Civil Liberties Protection", "scales", 110, "Require warrants and court oversight for surveillance, limiting signals intelligence.").all(&["civil_service"]).not(&["usa_homeland"])
            .open(&[C::Elected]).gives(&[R::Law(S::CommunityPolicing), R::Group(G::Civic, 8), R::Legitimacy(5), R::Service(B::Signals, -5)]),
        focus("usa_emergency", STA, "Permanent Emergency Powers", "siren", 60, "Extend rule by decree and create a domestic secret police.").open(&[C::Unelected])
            .gives(&[R::Spirit("usa_command"), R::Law(S::SecretPolice), R::World(-6)]),
        focus("usa_restore", STA, "Constitutional Restoration", "scroll", 100, "End emergency rule and restore the presidency and Congress under the Constitution.").all(&["usa_emergency"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Approval, 8), R::World(5)]).lean(14),
        focus("usa_2", WOR, "Global Leadership", "globe", 130, "Lead alliances and international institutions in responding to major crises.").all(&["foreign_service"]).not(&["usa_come_home"])
            .gives(&[R::Gain(E::InfluenceGain, 6), R::Cohesion(6), R::Spirit("usa_world_order")]).lean(14),
        focus("usa_come_home", WOR, "Reduced Overseas Role", "house", 120, "Close foreign bases and cut commitments, weakening alliances but saving money.").all(&["foreign_service"]).not(&["usa_2"])
            .gives(&[R::Spirit("usa_fortress"), R::Cohesion(-10), R::Gain(E::Approval, 5), R::Gain(E::Procurement, 8)]),
        focus("usa_pacific", WOR, "Pacific Priority", "waves", 150, "Shift diplomatic and military attention to Asia, deepening ties with Japan.").all(&["usa_2"]).not(&["usa_engage"])
            .gives(&[R::Heat(F::Taiwan, 6), R::Region("southeast_asia", 4), R::Toward("JPN", 8), R::Toward("CHN", -10), R::Treaty("JPN", D::Technology, D::Basing)]),
        focus("usa_engage", WOR, "Engagement with Beijing", "handshake", 140, "Expand trade with China to lower tension, despite concern over American jobs.").any(&["usa_2", "usa_come_home"]).not(&["usa_pacific"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Heat(F::Taiwan, -10), R::Group(G::Labour, -5), R::Factory(Good::Consumer)]),
        focus("usa_holy_land", WOR, "Levant Peace Conference", "peace", 160, "Bring the parties together for extended talks under American mediation.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Levant, 22), R::Heat(F::Levant, -12), R::Gain(E::Prestige, 4)]),
        focus("usa_havana", WOR, "Normalisation with Cuba", "sailboat", 130, "Reopen the embassy in Havana and begin to ease half a century of hostility.").any(&["usa_engage", "usa_come_home", "usa_holy_land"])
            .gives(&[R::Toward("CUB", 16), R::Embassy("CUB"), R::Letter("usa_exiles", 200)]),
        mission("usa_hemisphere", WOR, "Good Neighbour Policy", "map", "Hold four Latin American states in the sphere.").all(&["summit_circuit"])
            .needs(&[C::Region("latin_america", 4)]).gives(&[R::Gain(E::Income, 6), R::Heat(F::Andes, -8), R::Gain(E::EnvoyEffect, 6)]),
        mission("usa_seven_friends", WOR, "Alliance Network", "shield_star", "Stand in alliance with five powers.").all(&["usa_2"])
            .needs(&[C::Allies(5)]).gives(&[R::Gain(E::Combat, 3), R::Gain(E::Influence, 40)]),
        focus("usa_3", ARM, "Full Spectrum Dominance", "airplane", 180, "Link land, sea, air and space forces in one command network.").all(&["joint_command"]).not(&["usa_dividend"])
            .gives(&[R::Gain(E::Combat, 5), R::Tech("networked_command"), R::Infamy(2)]).lean(6),
        focus("usa_dividend", ARM, "Peace Dividend", "dove", 120, "Close surplus bases and reduce the army while international tension is low.").all(&["force_review"]).not(&["usa_3"]).needs(&[C::TensionBelow(45)])
            .gives(&[R::Gain(E::Procurement, 10), R::Gain(E::Army, -6), R::Gain(E::Tension, -2), R::Group(G::Security, -7)]),
        focus("usa_shield", ARM, "National Missile Defence", "shield_chevron", 200, "Build a missile shield against limited attacks, over Russian and Chinese objections.").all(&["force_review"]).needs(&[C::Year(2003)])
            .gives(&[R::Tech("missile_defence"), R::Project("missile_shield"), R::Toward("RUS", -8), R::Toward("CHN", -5)]),
        focus("usa_drones", ARM, "Remotely Piloted Aircraft", "drone", 170, "Expand the use of armed drones, raising questions about accountability abroad.").any(&["usa_3", "usa_shield"]).needs(&[C::Year(2004)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Gain(E::Air, 8), R::Infamy(3)]),
        focus("usa_next_century", ARM, "Alliance Modernisation", "strategy", 220, "Update alliance commitments, planning and forces for new threats.").any(&["usa_seven_friends", "usa_drones"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::EnvoySlots, 1), R::Cohesion(10), R::Doctrine(Doctrine::Firepower)]),
    ],
    spirits: &[
        spirit("usa_bubble", "Technology Share Boom", "chart_line_up", "Investors pay very high prices for technology firms with little or no profit.", &[(E::Income, 8)], End::Years(2)).opening(),
        spirit("usa_new_economy", "The New Economy", "cpu", "Fast networks and technology firms raise growth and research.", &[(E::Research, 5), (E::Income, 6)], End::Years(12)),
        spirit("usa_rules", "Financial Oversight", "gavel", "Stricter rules make banking safer and restore public confidence.", &[(E::PublicMood, 1), (E::Income, 5)], End::Years(12)),
        spirit("usa_truce", "Political Truce", "handshake", "Less partisan conflict improves public life and influence abroad.", &[(E::PublicMood, 1), (E::InfluenceGain, 4)], End::Years(8)),
        spirit("usa_command", "Government by Decree", "siren", "Emergency powers have replaced normal constitutional government.", &[(E::Covert, 15), (E::PublicMood, -2)], End::Rule),
        spirit("usa_world_order", "Rules-Based Order", "globe", "Leadership in international institutions supports American diplomacy.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 4)], End::While(C::InfamyBelow(45))),
        spirit("usa_fortress", "Reduced Commitments", "castle_turret", "Savings at home come with declining influence abroad.", &[(E::Covert, 10), (E::Income, 10), (E::InfluenceGain, -5)], End::Years(12)),
    ],
    letters: &[
        letter("usa_exiles", "Exile Protest in Miami", "Cuban exile families are protesting against talks with Havana, while others hope to travel.", &[
            ("Continue the talks", &[R::Offer("CUB", Pact::Trade), R::Party(-8)]),
            ("Suspend the talks", &[R::Toward("CUB", -8), R::Party(8)]),
        ]),
    ],
};
