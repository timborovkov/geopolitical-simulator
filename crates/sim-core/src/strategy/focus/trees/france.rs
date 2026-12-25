//! France. Background: president and prime minister from rival camps, cheap nuclear power,
//! a strong state, restless suburbs, a common currency about to reach people's pockets,
//! and close, disputed ties with former colonies.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "FRA",
    motto: "An independent voice at the centre of Europe",
    limbs: ["Economic Planning", "Society and Equality", "The Republic", "Europe and Beyond", "The Armies"],
    trunk: [
        local("National Planning Commission", "Use the planning commission to coordinate public investment with industry.", &[]),
        local("Nuclear Power Expansion", "Build on the nuclear plants that supply most of the country's electricity.", &[]),
        local("Regional Farm Protection", "Defend protected regional products and support the farmers who make them.", &[R::Group(G::Farmers, 8)]),
        local("Luxury and Rail Exports", "Promote French luxury goods, trains and engineering in foreign markets.", &[R::Factory(Good::Consumer)]),
        local("Public Ombudsman", "Strengthen the office that handles citizens' complaints against the administration.", &[]),
        local("Civil Service Schools", "Widen entry to the elite schools that train senior officials.", &[]),
        local("Thirty-Five Hour Week", "Shorten the working week to spread employment, against the objections of business.", &[R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        local("Diplomatic Service Renewal", "Modernise the foreign ministry and its worldwide network of embassies.", &[]),
        local("Paris Summits", "Host regular summits in Paris, with particular attention to North Africa.", &[R::Region("north_africa", 3)]),
        local("Sahel Signals Network", "Expand signals intelligence across the Sahara and the Sahel.", &[]),
        local("End of Conscription", "Complete the change from conscription to a volunteer army.", &[R::Law(S::VolunteerArmy)]),
        local("Force Projection Command", "Create a joint command able to deploy forces abroad within days.", &[R::Commander]),
    ],
    late: super::late::FRA,
    own: &[
        focus("fra_champions", ECO, "National Champions", "trophy", 140, "Merge and support large industrial firms under state guidance.").all(&["growth_compact"]).not(&["fra_loosen"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Vehicles), R::Factory(Good::Arms), R::Group(G::Labour, 5)]).lean(6),
        focus("fra_loosen", ECO, "Labour Market Deregulation", "trend_up", 140, "Ease hiring and dismissal rules to encourage new firms, at the risk of strikes.").all(&["growth_compact"]).not(&["fra_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("fra_startup"), R::Unrest(8), R::Group(G::Labour, -8), R::Letter("fra_strike", 90)]),
        focus("fra_euro", ECO, "Common Currency Adoption", "coins", 110, "Bring the common currency into daily use and remove exchange costs with partner countries.").all(&["export_offensive"]).open(&[C::Org(OrgField::Economic)])
            .gives(&[R::Spirit("fra_common_coin"), R::Cohesion(5)]).lean(10),
        focus("fra_new_reactors", ECO, "New Reactor Programme", "nuclear_plant", 200, "Build new nuclear reactors to secure long-term electricity supply.").all(&["energy_security"]).not(&["fra_sun"]).needs(&[C::Year(2006)])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Tech("advanced_reactors"), R::Law(S::EnergyIndependence)]).lean(8),
        focus("fra_sun", ECO, "Renewable Energy Shift", "wind", 170, "Move investment from nuclear power to wind and solar energy.").all(&["energy_security"]).not(&["fra_new_reactors"]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Group(G::Civic, 7), R::Group(G::Labour, -4)]),
        mission("fra_airframe", ECO, "Toulouse Aircraft Industry", "airplane", "Run a vehicle and aircraft industry of level fourteen and sell abroad.").any(&["fra_champions", "fra_loosen"])
            .needs(&[C::Industry(Good::Vehicles, 14), C::Exports(Good::Vehicles)]).gives(&[R::Gain(E::Income, 7), R::Tech("low_cost_aviation"), R::Gain(E::Prestige, 4)]),
        focus("fra_star", ECO, "Fusion Research in Provence", "atom", 220, "Host an international fusion experiment and the scientists who will run it.").any(&["fra_new_reactors", "fra_sun"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("fusion_experiment"), R::Gain(E::Research, 4)]),
        focus("fra_1", SOC, "Cultural Exception", "music", 75, "Protect French film, music and broadcasting in trade talks, despite American objections.").all(&["social_contract"])
            .gives(&[R::Gain(E::Prestige, 4), R::Gain(E::InfluenceGain, 3), R::Toward("USA", -3)]).lean(8),
        focus("fra_suburbs", SOC, "Suburban Renewal", "buildings", 140, "Invest in transport, training and local policing in deprived suburbs.").all(&["social_contract"]).not(&["fra_firm_hand"])
            .gives(&[R::EndSpirit("fra_burning_cars"), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20), R::Law(S::CommunityPolicing)]),
        focus("fra_firm_hand", SOC, "Suburban Security Plan", "shield", 100, "Send more police to deprived suburbs, at the risk of confrontation.").all(&["social_contract"]).not(&["fra_suburbs"])
            .gives(&[R::EndSpirit("fra_burning_cars"), R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Unrest(4)]),
        focus("fra_laicite", SOC, "Secular Schools", "book", 110, "Enforce religious neutrality in public schools, over the objections of faith groups.").all(&["fra_1"]).not(&["fra_faiths"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Faith, -7), R::Group(G::Professionals, 5), R::Legitimacy(3)]),
        focus("fra_faiths", SOC, "Interfaith Council", "church", 110, "Give religious communities a regular forum with the state.").all(&["fra_1"]).not(&["fra_laicite"])
            .gives(&[R::Group(G::Faith, 8), R::Unrest(-5), R::Region("north_africa", 3)]),
        focus("fra_pensions", SOC, "Higher Retirement Age", "hourglass", 160, "Raise the retirement age to repair the pension system, despite certain protests.").any(&["fra_champions", "fra_loosen"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Income, 14), R::Unrest(9), R::Group(G::Labour, -10), R::Gain(E::Approval, -4)]),
        focus("fra_cradle", SOC, "Family and Childcare Policy", "heart", 130, "Extend public childcare and health services for families.").any(&["fra_suburbs", "fra_faiths"])
            .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1)]),
        focus("fra_quinquennat", STA, "Five-Year Presidency", "calendar", 90, "Align the presidential and parliamentary terms to avoid divided government.").all(&["open_government"]).not(&["fra_sixth"])
            .open(&[C::Elected]).gives(&[R::Law(S::PresidentialRule), R::Wing(Wing::Centre, 5), R::Legitimacy(4)]),
        focus("fra_sixth", STA, "Sixth Republic", "scroll", 170, "Replace presidential government with a parliamentary system and proportional elections.").all(&["open_government"]).not(&["fra_quinquennat"])
            .open(&[C::Elected]).gives(&[R::Law(S::ParliamentaryRule), R::Law(S::ProportionalBallot), R::Wing(Wing::Reform, 6)]).lean(-10),
        focus("fra_regions", STA, "Decentralisation", "map", 130, "Transfer powers and budgets from Paris to the regions.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Unrest(-4), R::Legitimacy(3)]),
        focus("fra_salvation", STA, "Committee of Public Order", "siren", 60, "Place government under emergency military authority, at a cost in foreign relations.").open(&[C::Unelected])
            .gives(&[R::Spirit("fra_order"), R::Unrest(-7), R::World(-5)]),
        focus("fra_barricades", STA, "Recall of the Assembly", "bank", 110, "Reconvene parliament and restore constitutional government.").all(&["fra_salvation"]).open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Approval, 7), R::World(4)]).lean(14),
        focus("fra_2", WOR, "European Power", "flag", 150, "Lead a stronger Europe through close partnership with Germany.").all(&["foreign_service"]).not(&["fra_gaullist"])
            .gives(&[R::Cohesion(8), R::Offer("DEU", Pact::Alliance), R::Spirit("fra_motor")]).lean(8),
        focus("fra_gaullist", WOR, "Gaullist Independence", "star", 140, "Keep distance from the blocs and open separate ties with Russia and China.").all(&["foreign_service"]).not(&["fra_2"])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Toward("USA", -8), R::Toward("RUS", 8), R::Toward("CHN", 8), R::Cohesion(-6)]),
        focus("fra_3", WOR, "Francophone Cooperation", "book", 120, "Strengthen political and educational ties with French-speaking countries.").all(&["summit_circuit"]).not(&["fra_end_afrique"])
            .gives(&[R::Region("africa", 6), R::Foothold("CIV", 10), R::Foothold("SEN", 10), R::Letter("fra_coup", 500)]).lean(6),
        focus("fra_end_afrique", WOR, "Reform of Africa Policy", "door_open", 130, "End special arrangements with former colonies and deal with African states as equals.").all(&["summit_circuit"]).not(&["fra_3"])
            .gives(&[R::Region("africa", -2), R::Gain(E::Prestige, 6), R::Infamy(-6), R::Toward("ZAF", 10), R::Gain(E::Income, 6)]),
        focus("fra_middle_sea", WOR, "Mediterranean Union", "waves", 160, "Create a permanent forum for states around the Mediterranean.").any(&["fra_3", "fra_end_afrique"])
            .gives(&[R::Region("north_africa", 6), R::Talks(F::Levant, 10), R::Foothold("LBN", 12)]),
        mission("fra_sahel", WOR, "Sahel Partnership", "drop", "Hold four African states in the sphere.").any(&["fra_3", "fra_middle_sea"])
            .needs(&[C::Region("africa", 4)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Heat(F::GreatLakes, -10), R::Gain(E::Prestige, 4)]),
        mission("fra_mediator", WOR, "Levant Mediation", "dove", "See the Levant quiet, or settled.").any(&["fra_middle_sea", "fra_gaullist"])
            .needs(&[C::Quiet(F::Levant, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Influence, 30)]),
        focus("fra_bomb_doctrine", ARM, "Minimum Nuclear Deterrent", "shield_star", 130, "Rely on a small, survivable submarine deterrent.").all(&["force_review"]).not(&["fra_euro_army"])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Prestige, 3), R::Doctrine(Doctrine::Depth)]),
        focus("fra_euro_army", ARM, "European Corps", "shield", 170, "Expand joint units and arms procurement with Germany.").all(&["force_review"]).not(&["fra_bomb_doctrine"]).open(&[C::Ally("DEU")])
            .gives(&[R::Treaty("DEU", D::Arms, D::Research), R::Gain(E::Procurement, 6), R::Cohesion(5)]),
        focus("fra_legion", ARM, "Rapid Intervention Force", "parachute", 140, "Keep the Foreign Legion and airborne units ready to deploy at short notice.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Army, 5), R::Gain(E::Readiness, 10), R::Infamy(2)]),
        focus("fra_constellation", ARM, "Satellite Navigation", "compass", 200, "Build a satellite navigation system under European control.").any(&["fra_bomb_doctrine", "fra_euro_army"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Project("navigation_fleet")]),
        focus("fra_autonomy", ARM, "Strategic Autonomy", "strategy", 220, "Fund arms production and forces that can act without outside support.").any(&["fra_constellation", "fra_legion"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Combat, 4), R::Gain(E::InfluenceGain, 5), R::Method(Good::Arms, PlantMethod::Automated)]),
    ],
    spirits: &[
        spirit("fra_burning_cars", "Suburban Tension", "warning", "Unemployment and poor relations with police keep tension high in many suburbs.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("fra_startup", "Start-Up Support", "lightbulb", "Easier rules and public support attract new technology firms.", &[(E::Income, 9), (E::Research, 3)], End::Years(12)),
        spirit("fra_common_coin", "Common Currency", "coins", "Trade and travel with partner countries no longer carry exchange costs.", &[(E::Income, 9)], End::While(C::Org(OrgField::Economic))),
        spirit("fra_order", "State of Siege", "siren", "Curfews and wide police powers suppress opposition and public life.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
        spirit("fra_motor", "Franco-German Partnership", "engine", "Close cooperation with Germany gives France more weight in Europe.", &[(E::InfluenceGain, 5), (E::Income, 5)], End::While(C::Friend("DEU", 40))),
    ],
    letters: &[
        letter("fra_strike", "General Strike in Paris", "Strikes against the labour reform have stopped trains, post and refuse collection.", &[
            ("Withdraw the disputed clause", &[R::Unrest(-8), R::Group(G::Labour, 6), R::Gain(E::Prestige, -2)]),
            ("Keep the reform", &[R::Gain(E::Approval, -4), R::Unrest(4), R::Gain(E::Income, 6)]),
        ]),
        letter("fra_coup", "Coup Attempt in West Africa", "A friendly president faces a coup and asks France to send several hundred soldiers.", &[
            ("Evacuate the embassy only", &[R::Region("africa", -1), R::Infamy(-3)]),
            ("Send the soldiers", &[R::Foothold("CIV", 14), R::Infamy(5), R::Toward("ZAF", -6), R::Gain(E::Cash, -10)]),
        ]),
    ],
};
