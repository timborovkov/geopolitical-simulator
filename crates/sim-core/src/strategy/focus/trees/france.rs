//! France. Background: president and prime minister from rival camps, cheap nuclear power,
//! a strong state, restless suburbs, a common currency about to reach people's pockets,
//! and close, disputed ties with former colonies.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "FRA",
    motto: "Grandeur, with a proper lunch",
    limbs: ["The Plan", "Liberty and Equality", "The Republic", "Europe and Beyond", "The Armies"],
    trunk: [
        local("The Commissariat Returns", "A plan, a map and six handsome volumes.", &[]),
        local("All-Electric, All-French", "Four kilowatts in five already come from the atom. Sell the fifth.", &[]),
        local("Terroir", "Three hundred cheeses must be defended, one by one.", &[R::Group(G::Farmers, 8)]),
        local("Luxury and Turbines", "Perfume pays the bills. So do very fast trains.", &[R::Factory(Good::Consumer)]),
        local("The Mediator's Office", "Citizens complain in writing. For the first time, someone writes back.", &[]),
        local("The Grand Schools", "The best pupils run the country. Let in a few new accents.", &[]),
        local("The Thirty-Five Hours", "Work less, live more, argue about both.", &[R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        local("The Quai Wakes", "Excellent wine, better telegrams.", &[]),
        local("The Evening of Nations", "Every leader gets a chandelier.", &[R::Region("north_africa", 3)]),
        local("Ears over the Sahel", "Two aircraft, one desert and a lot of static.", &[]),
        local("Farewell to Conscription", "The last class hands in its boots.", &[R::Law(S::VolunteerArmy)]),
        local("Projection", "From barracks to anywhere in four days.", &[R::Commander]),
    ],
    late: super::late::FRA,
    own: &[
        focus("fra_champions", ECO, "National Champions", "trophy", 140, "Merge three firms, give one a flag, call it strategy.").all(&["growth_compact"]).not(&["fra_loosen"])
            .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Vehicles), R::Factory(Good::Arms), R::Group(G::Labour, 5)]).lean(6),
        focus("fra_loosen", ECO, "Loosen the Corset", "trend_up", 140, "Easier hiring, easier firing, harder Septembers.").all(&["growth_compact"]).not(&["fra_champions"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("fra_startup"), R::Unrest(8), R::Group(G::Labour, -8), R::Letter("fra_strike", 90)]),
        focus("fra_euro", ECO, "The New Money", "coins", 110, "One coin from Lisbon to Helsinki. Bakers round up.").all(&["export_offensive"]).open(&[C::Bloc(BlocKind::Economic)])
            .gives(&[R::Spirit("fra_common_coin"), R::Cohesion(5)]).lean(10),
        focus("fra_new_reactors", ECO, "The Second Atom", "nuclear_plant", 200, "The old plants were built in fifteen years. The new one takes a little longer.").all(&["energy_security"]).not(&["fra_sun"]).needs(&[C::Year(2006)])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Tech("advanced_reactors"), R::Law(S::EnergyIndependence)]).lean(8),
        focus("fra_sun", ECO, "Sun, Wind and Doubt", "wind", 170, "The atom had a good run. Try the weather.").all(&["energy_security"]).not(&["fra_new_reactors"]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Group(G::Civic, 7), R::Group(G::Labour, -4)]),
        mission("fra_airframe", ECO, "Wings over Toulouse", "airplane", "Run a vehicle and aircraft industry of level fourteen and sell abroad.").any(&["fra_champions", "fra_loosen"])
            .needs(&[C::Industry(Good::Vehicles, 14), C::Exports(Good::Vehicles)]).gives(&[R::Gain(E::Income, 7), R::Tech("low_cost_aviation"), R::Gain(E::Prestige, 4)]),
        focus("fra_star", ECO, "A Star in Provence", "atom", 220, "Thirty-five countries build one very hot doughnut.").any(&["fra_new_reactors", "fra_sun"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("fusion_experiment"), R::Gain(E::Research, 4)]),
        focus("fra_1", SOC, "Exception Culturelle", "music", 75, "A film is not a tin of beans.").all(&["social_contract"])
            .gives(&[R::Gain(E::Prestige, 4), R::Gain(E::InfluenceGain, 3), R::Toward("USA", -3)]).lean(8),
        focus("fra_suburbs", SOC, "Jobs for the Suburbs", "buildings", 140, "Tram lines, training and landlords with telephones.").all(&["social_contract"]).not(&["fra_firm_hand"])
            .gives(&[R::EndSpirit("fra_burning_cars"), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20), R::Law(S::CommunityPolicing)]),
        focus("fra_firm_hand", SOC, "Order on the Estates", "shield", 100, "More vans, shorter tempers.").all(&["social_contract"]).not(&["fra_suburbs"])
            .gives(&[R::EndSpirit("fra_burning_cars"), R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Unrest(4)]),
        focus("fra_laicite", SOC, "The Secular School", "book", 110, "The classroom belongs to the Republic. The gate is where the argument starts.").all(&["fra_1"]).not(&["fra_faiths"])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Faith, -7), R::Group(G::Professionals, 5), R::Legitimacy(3)]),
        focus("fra_faiths", SOC, "A Table for All Faiths", "church", 110, "Five clergymen, one long table and a caterer with a headache.").all(&["fra_1"]).not(&["fra_laicite"])
            .gives(&[R::Group(G::Faith, 8), R::Unrest(-5), R::Region("north_africa", 3)]),
        focus("fra_pensions", SOC, "Two More Years", "hourglass", 160, "The sums are simple. The streets are not.").any(&["fra_champions", "fra_loosen"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Income, 14), R::Unrest(9), R::Group(G::Labour, -10), R::Gain(E::Approval, -4)]),
        focus("fra_cradle", SOC, "Cradles of the Republic", "heart", 130, "The best nurseries in Europe, and the birth rate to show for it.").any(&["fra_suburbs", "fra_faiths"])
            .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1)]),
        focus("fra_quinquennat", STA, "The Five-Year Mandate", "calendar", 90, "One president, one parliament, one term each. No more shared kitchens.").all(&["open_government"]).not(&["fra_sixth"])
            .open(&[C::Elected]).gives(&[R::Law(S::PresidentialRule), R::Wing(Wing::Centre, 5), R::Legitimacy(4)]),
        focus("fra_sixth", STA, "A Sixth Republic", "scroll", 170, "The fifth was written for one very tall man.").all(&["open_government"]).not(&["fra_quinquennat"])
            .open(&[C::Elected]).gives(&[R::Law(S::ParliamentaryRule), R::Law(S::ProportionalBallot), R::Wing(Wing::Reform, 6)]).lean(-10),
        focus("fra_regions", STA, "Paris Lets Go", "map", 130, "Regions receive powers, budgets and roundabouts.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Unrest(-4), R::Legitimacy(3)]),
        focus("fra_salvation", STA, "Committee of Public Order", "siren", 60, "A tired general reads a statement in front of a flag.").open(&[C::Unelected])
            .gives(&[R::Spirit("fra_order"), R::Unrest(-7), R::World(-5)]),
        focus("fra_barricades", STA, "The Return of the Assembly", "bank", 110, "Reopen the chamber before someone else does it for you.").all(&["fra_salvation"]).open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Approval, 7), R::World(4)]).lean(14),
        focus("fra_2", WOR, "Europe Puissance", "flag", 150, "A Europe that speaks. Preferably in French.").all(&["foreign_service"]).not(&["fra_gaullist"])
            .gives(&[R::Cohesion(8), R::Offer("DEU", Pact::Alliance), R::Spirit("fra_motor")]).lean(8),
        focus("fra_gaullist", WOR, "A Certain Idea", "star", 140, "Friends with all, bound to none, seated in the front row.").all(&["foreign_service"]).not(&["fra_2"])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Toward("USA", -8), R::Toward("RUS", 8), R::Toward("CHN", 8), R::Cohesion(-6)]),
        focus("fra_3", WOR, "Francophonie", "book", 120, "Two hundred million people argue in the same language.").all(&["summit_circuit"]).not(&["fra_end_afrique"])
            .gives(&[R::Region("africa", 6), R::Foothold("CIV", 10), R::Foothold("SEN", 10), R::Letter("fra_coup", 500)]).lean(6),
        focus("fra_end_afrique", WOR, "Close the Old Accounts", "door_open", 130, "No more telephone calls at midnight. Embassies, not governors.").all(&["summit_circuit"]).not(&["fra_3"])
            .gives(&[R::Region("africa", -2), R::Gain(E::Prestige, 6), R::Infamy(-6), R::Toward("ZAF", 10), R::Gain(E::Income, 6)]),
        focus("fra_middle_sea", WOR, "Union of the Middle Sea", "waves", 160, "Everyone who shares the water shares a secretariat.").any(&["fra_3", "fra_end_afrique"])
            .gives(&[R::Region("north_africa", 6), R::Talks(F::Levant, 10), R::Foothold("LBN", 12)]),
        mission("fra_sahel", WOR, "The Wells of the Sahel", "drop", "Hold four African states in the sphere.").any(&["fra_3", "fra_middle_sea"])
            .needs(&[C::Region("africa", 4)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Heat(F::GreatLakes, -10), R::Gain(E::Prestige, 4)]),
        mission("fra_mediator", WOR, "The Honest Broker", "dove", "See the Levant quiet, or settled.").any(&["fra_middle_sea", "fra_gaullist"])
            .needs(&[C::Quiet(F::Levant, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Influence, 30)]),
        focus("fra_bomb_doctrine", ARM, "Strictly Sufficient", "shield_star", 130, "Enough to be left alone, and not one euro more.").all(&["force_review"]).not(&["fra_euro_army"])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Prestige, 3), R::Doctrine(Doctrine::Depth)]),
        focus("fra_euro_army", ARM, "A European Corps", "shield", 170, "Five languages, one mess, no agreement on breakfast.").all(&["force_review"]).not(&["fra_bomb_doctrine"]).open(&[C::Ally("DEU")])
            .gives(&[R::Treaty("DEU", D::Arms, D::Research), R::Gain(E::Procurement, 6), R::Cohesion(5)]),
        focus("fra_legion", ARM, "Always Ready", "parachute", 140, "The legion is in the air before the minister is on it.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Army, 5), R::Gain(E::Readiness, 10), R::Infamy(2)]),
        focus("fra_constellation", ARM, "Our Own Stars", "compass", 200, "Satellites nobody else can switch off.").any(&["fra_bomb_doctrine", "fra_euro_army"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Project("navigation_fleet")]),
        focus("fra_autonomy", ARM, "Strategic Autonomy", "strategy", 220, "The phrase is thirty years old. Now it has a budget.").any(&["fra_constellation", "fra_legion"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Combat, 4), R::Gain(E::InfluenceGain, 5), R::Method(Good::Arms, PlantMethod::Automated)]),
    ],
    spirits: &[
        spirit("fra_burning_cars", "Suburbs on Edge", "warning", "One bad evening from the front page.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("fra_startup", "Start-Up Nation", "lightbulb", "A railway hall full of beanbags.", &[(E::Income, 9), (E::Research, 3)], End::Years(12)),
        spirit("fra_common_coin", "One Coin", "coins", "Holidays without arithmetic.", &[(E::Income, 9)], End::While(C::Bloc(BlocKind::Economic))),
        spirit("fra_order", "State of Siege", "siren", "The cafés close at ten.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
        spirit("fra_motor", "The Motor of Europe", "engine", "Two old enemies with one steering wheel.", &[(E::InfluenceGain, 5), (E::Income, 5)], End::While(C::Friend("DEU", 40))),
    ],
    letters: &[
        letter("fra_strike", "Paris Stands Still", "No trains, no post, and the bin lorries are parked across the boulevard.", &[
            ("Withdraw the worst clause", &[R::Unrest(-8), R::Group(G::Labour, 6), R::Gain(E::Prestige, -2)]),
            ("Sit it out", &[R::Gain(E::Approval, -4), R::Unrest(4), R::Gain(E::Income, 6)]),
        ]),
        letter("fra_coup", "A Midnight Call from Africa", "An old friend's palace is surrounded. He asks for a few hundred soldiers.", &[
            ("Send aircraft for the embassy only", &[R::Region("africa", -1), R::Infamy(-3)]),
            ("Send the soldiers", &[R::Foothold("CIV", 14), R::Infamy(5), R::Toward("ZAF", -6), R::Gain(E::Cash, -10)]),
        ]),
    ],
};
