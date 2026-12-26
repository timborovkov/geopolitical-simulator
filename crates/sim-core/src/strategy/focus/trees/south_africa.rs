//! South Africa. Background: six years after its first free election, with mines and heavy
//! industry, very high unemployment and inequality, a fast-growing epidemic, cheap coal
//! power without new plants, and great moral standing on its continent.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "ZAF",
    motto: "A young democracy with deep inequality",
    limbs: ["Mines and Industry", "Homes and Health", "The Republic", "The Continent", "The Defence Force"],
    trunk: [
        local("Growth and Jobs Plan", "Control the budget while investing in jobs, despite union criticism.", &[]),
        local("Power Supply Plan", "Plan new generating capacity after official warnings of future shortages.", &[]),
        local("Farm Support and Reform", "Raise production while helping new farmers gain land and training.", &[R::Group(G::Farmers, 4)]),
        local("Vehicle Exports", "Support car plants that sell to Europe and other foreign markets.", &[R::Factory(Good::Vehicles)]),
        local("Constitutional Court", "Protect the independence of the country's highest constitutional court.", &[R::Legitimacy(3)]),
        local("Unified Civil Service", "Complete the merger of separate apartheid-era administrations.", &[]),
        local("Public Housing Programme", "Build basic homes with water, sanitation and secure tenure.", &[]),
        local("Diplomatic Return", "Expand embassies after the end of international isolation.", &[]),
        local("African Summit Diplomacy", "Host African leaders and support stronger continental institutions.", &[R::Region("africa", 3)]),
        local("Intelligence Reform", "Review old intelligence files and establish civilian oversight.", &[]),
        local("Integrated Defence Force", "Complete the merger of former government and liberation armies.", &[]),
        local("Coastal Joint Patrols", "Coordinate naval and air patrols against smuggling.", &[]),
    ],
    late: super::late::ZAF,
    own: &[
        focus("zaf_1", ECO, "Black Economic Empowerment", "users", 140, "Widen Black ownership and management in business through agreed targets.").all(&["growth_compact"])
            .gives(&[R::Spirit("zaf_shares"), R::Group(G::Business, -3), R::Group(G::Professionals, 5), R::Party(6)]).lean(10),
        focus("zaf_open", ECO, "Open to Investment", "trend_up", 140, "Lower trade barriers and deregulate, over union objections.").all(&["zaf_1"]).not(&["zaf_developmental"])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 12), R::Group(G::Labour, -8), R::Group(G::Business, 7)]),
        focus("zaf_developmental", ECO, "State-Led Development", "factory", 150, "Direct public credit and contracts towards steel, machinery and infrastructure.").all(&["zaf_1"]).not(&["zaf_open"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Group(G::Labour, 6), R::Letter("zaf_brothers", 1800)]),
        focus("zaf_beneficiate", ECO, "Mineral Processing", "seal", 140, "Refine more gold, platinum and diamonds before export.").any(&["zaf_open", "zaf_developmental"])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Metals), R::Tech("advanced_alloys")]),
        focus("zaf_big_coal", ECO, "New Coal Power Stations", "factory", 190, "Build two large coal stations to secure supply, at high public cost.").all(&["energy_security"]).not(&["zaf_sun_plan"])
            .gives(&[R::Gain(E::EnergyCapacity, 10), R::Factory(Good::Coal), R::Gain(E::Cash, -35), R::Group(G::Labour, 4)]),
        focus("zaf_sun_plan", ECO, "Karoo Solar Power", "leaf", 170, "Build solar plants in the dry interior, despite concern among coal workers.").all(&["energy_security"]).not(&["zaf_big_coal"])
            .gives(&[R::Tech("cheap_solar"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 5), R::Group(G::Labour, -4)]),
        focus("zaf_load_shedding", ECO, "End of Power Cuts", "lightning", 180, "Repair plants and transmission lines to end planned outages.").any(&["zaf_big_coal", "zaf_sun_plan"]).needs(&[C::EnergyBelow(85)])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Project("power_spine"), R::Gain(E::PublicMood, 1)]),
        focus("zaf_gateway", ECO, "Gateway to Africa", "package", 170, "Support South African retailers, banks and services in continental markets.").any(&["zaf_beneficiate", "export_offensive"])
            .gives(&[R::Region("africa", 4), R::Factory(Good::Services), R::Gain(E::Income, 6)]).lean(5),
        mission("zaf_metal_house", ECO, "Metal and Coal Exports", "stack", "Sell more metals and coal than you buy, with an industry level of twenty.").all(&["zaf_beneficiate"])
            .needs(&[C::Exports(Good::Metals), C::Industry(Good::Metals, 20)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),
        focus("zaf_treat", SOC, "HIV Treatment Programme", "pill", 130, "Provide antiretroviral medicine through the public health system.").all(&["social_contract"]).not(&["zaf_denial"])
            .gives(&[R::EndSpirit("zaf_epidemic"), R::Tech("universal_vaccination"), R::Gain(E::Cash, -30), R::Gain(E::PublicMood, 1), R::Gain(E::Prestige, 4)]).lean(12),
        focus("zaf_denial", SOC, "Delay HIV Treatment", "question", 80, "Withhold effective medicine to save money. Deaths and public anger will rise.").all(&["social_contract"]).not(&["zaf_treat"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::Approval, -6), R::Unrest(8), R::Group(G::Professionals, -9), R::Letter("zaf_court_order", 300)]).lean(-20),
        focus("zaf_grants", SOC, "Social Grants", "hand_heart", 120, "Extend regular payments to children, pensioners and people with disabilities.").any(&["zaf_treat", "zaf_1"])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::PublicMood, 1), R::Unrest(-4), R::Gain(E::Income, -5)]),
        focus("zaf_land_talk", SOC, "Negotiated Land Reform", "handshake", 150, "Buy land at agreed prices and transfer it to new owners through the courts.").all(&["harvest_guarantee"]).not(&["zaf_land_now"])
            .gives(&[R::Group(G::Farmers, 5), R::Unrest(-3), R::Gain(E::Cash, -15), R::Legitimacy(4)]).lean(6),
        focus("zaf_land_now", SOC, "Rapid Land Expropriation", "tractor", 130, "Take land without waiting for agreed sales, risking investment and food output.").all(&["harvest_guarantee"]).not(&["zaf_land_talk"])
            .gives(&[R::Party(14), R::Gain(E::FoodCapacity, -4), R::Group(G::Business, -10), R::Group(G::Labour, 7), R::Toward("GBR", -8)]).lean(-6),
        focus("zaf_maths", SOC, "School Improvement", "student", 160, "Train mathematics teachers and supply books to underfunded schools.").any(&["zaf_grants", "zaf_treat"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 3), R::Tech("open_universities")]),
        focus("zaf_cup", SOC, "Football World Cup", "trophy", 170, "Host the tournament to gain prestige and tourism, at public expense.").any(&["zaf_maths", "zaf_gateway"]).needs(&[C::Prestige(46)])
            .gives(&[R::Gain(E::Prestige, 8), R::World(4), R::Gain(E::Cash, -30), R::Gain(E::PublicMood, 1)]),
        focus("zaf_truth", STA, "Truth and Reconciliation", "scroll", 110, "Complete public hearings on apartheid crimes and act on their findings.").all(&["open_government"])
            .gives(&[R::Legitimacy(6), R::Unrest(-5), R::Gain(E::Prestige, 4)]).lean(8),
        focus("zaf_broad_church", STA, "Governing Alliance Unity", "users_three", 110, "Keep unions, communists and business supporters within the governing alliance.").all(&["zaf_truth"]).not(&["zaf_open_contest"])
            .gives(&[R::Party(12), R::Wing(Wing::OldGuard, 5), R::Gain(E::LegislativeSupport, 6), R::Legitimacy(-3)]),
        focus("zaf_open_contest", STA, "Open Political Competition", "scales", 140, "Strengthen transparency and accept a stronger challenge to the ruling party.").all(&["zaf_truth"]).not(&["zaf_broad_church"]).open(&[C::Elected])
            .gives(&[R::Law(S::OpenRecords), R::Legitimacy(8), R::Party(-8), R::Group(G::Civic, 8)]),
        focus("zaf_state_repair", STA, "State Capacity Reform", "wrench", 180, "Investigate corruption and rebuild public companies and agencies.").any(&["zaf_broad_church", "zaf_open_contest"]).needs(&[C::Finished(20)])
            .gives(&[R::Gain(E::Administration, 7), R::Gain(E::Income, 7), R::Legitimacy(5)]),
        focus("zaf_curfew", STA, "Emergency Curfew", "siren", 60, "Restore curfews and wide police powers, recalling the methods of apartheid.").open(&[C::Unelected])
            .gives(&[R::Spirit("zaf_shadow"), R::World(-8), R::Unrest(5), R::Group(G::Security, 7)]).lean(-10),
        focus("zaf_long_queue", STA, "Return to Free Elections", "users", 90, "End emergency rule and hold open elections for every citizen.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(7), R::Gain(E::Prestige, 4)]).lean(20),
        focus("zaf_2", WOR, "African Renaissance", "globe", 150, "Promote growth, infrastructure and political cooperation across Africa.").all(&["foreign_service"])
            .gives(&[R::Region("africa", 6), R::Gain(E::InfluenceGain, 4), R::Gain(E::Prestige, 3)]).lean(12),
        focus("zaf_quiet", WOR, "Quiet Diplomacy", "ear", 110, "Use private talks with Zimbabwe instead of public criticism.").all(&["zaf_2"]).not(&["zaf_loud"])
            .gives(&[R::Foothold("ZWE", 14), R::Toward("GBR", -6), R::Region("africa", 2), R::Group(G::Civic, -4)]),
        focus("zaf_loud", WOR, "Human Rights Diplomacy", "megaphone", 110, "Criticise abuses in Zimbabwe openly, at a cost to relations.").all(&["zaf_2"]).not(&["zaf_quiet"])
            .gives(&[R::Foothold("ZWE", -8), R::Toward("GBR", 8), R::Toward("USA", 6), R::Gain(E::Prestige, 6), R::Group(G::Civic, 7)]),
        focus("zaf_3", WOR, "Great Lakes Mediation", "handshake", 150, "Host peace talks for Burundi and the Congo.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::GreatLakes, 22), R::Heat(F::GreatLakes, -12), R::Foothold("BDI", 12), R::Foothold("COD", 10)]).lean(10),
        mission("zaf_quiet_lakes", WOR, "Peace in the Great Lakes", "dove", "See the war of the Great Lakes cool below thirty, or settled.").all(&["zaf_3"])
            .needs(&[C::Quiet(F::GreatLakes, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::EnvoyEffect, 8), R::Region("africa", 3)]),
        mission("zaf_union", WOR, "Leadership in Africa", "map", "Hold eight African states in the sphere.").all(&["zaf_2"])
            .needs(&[C::Region("africa", 8)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 5), R::Factory(Good::Services)]),
        focus("zaf_fifth_letter", WOR, "Emerging Powers", "plus", 160, "Offer trade agreements to China, India and Brazil.").any(&["zaf_quiet", "zaf_loud"]).needs(&[C::Friend("CHN", 15), C::Friend("IND", 30)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Offer("BRA", Pact::Trade), R::Gain(E::Influence, 20)]),
        focus("zaf_no_bomb", ARM, "Nuclear Disarmament", "peace", 100, "Use South Africa's decision to dismantle its nuclear weapons to promote disarmament.").all(&["force_review"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Tension, -2), R::Gain(E::EnvoyEffect, 5), R::Talks(F::Korea, 4)]).lean(8),
        focus("zaf_corvettes", ARM, "Naval and Air Procurement", "anchor", 150, "Buy warships, submarines and aircraft in contracts exposed to corruption.").all(&["force_review"]).not(&["zaf_ploughshares"])
            .gives(&[R::Gain(E::Navy, 14), R::Gain(E::Air, 8), R::Legitimacy(-6), R::Toward("DEU", 5)]),
        focus("zaf_ploughshares", ARM, "Defence Spending Limits", "plant", 100, "Limit weapons purchases and direct savings to social needs.").all(&["force_review"]).not(&["zaf_corvettes"])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::PublicMood, 1), R::Group(G::Security, -6)]),
        focus("zaf_standby", ARM, "African Standby Brigade", "shield", 180, "Train a rapid force for African peacekeeping missions.").all(&["joint_command"]).needs(&[C::Finished(6)])
            .gives(&[R::Gain(E::Army, 9), R::Commander, R::Region("africa", 3), R::Doctrine(Doctrine::Manoeuvre)]),
    ],
    spirits: &[
        spirit("zaf_epidemic", "HIV/AIDS Epidemic", "heart", "The epidemic is reducing life expectancy and taking skilled workers from public services.", &[(E::PublicMood, -1), (E::Income, -6)], End::Open).opening(),
        spirit("zaf_shares", "Broader Ownership", "chart_line_up", "New ownership rules create opportunity, though gains are uneven.", &[(E::Income, 6), (E::PublicMood, 1)], End::Years(10)),
        spirit("zaf_shadow", "Return to Repression", "lock", "Curfews and political policing have destroyed confidence at home and abroad.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -5)], End::Rule),
    ],
    letters: &[
        letter("zaf_court_order", "Court Orders HIV Treatment", "The highest court has ordered the government to provide medicine in public clinics.", &[
            ("Comply with the ruling", &[R::EndSpirit("zaf_epidemic"), R::Legitimacy(6), R::Gain(E::Cash, -30)]),
            ("Appeal and delay treatment", &[R::Legitimacy(-10), R::Unrest(8), R::Gain(E::Prestige, -5)]),
        ]),
        letter("zaf_brothers", "Business Influence Scandal", "A wealthy family is accused of influencing ministerial appointments and public contracts.", &[
            ("Open an inquiry", &[R::Legitimacy(6), R::Party(-14), R::Wing(Wing::Reform, 6)]),
            ("Reject the allegations", &[R::Legitimacy(-9), R::Gain(E::Administration, -4), R::Gain(E::Income, -5)]),
        ]),
    ],
};
