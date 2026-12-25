//! Poland. Background: ten years of steady growth after a hard change of economy, mines
//! and shipyards that cost more than they earn, two million small farms, four reforms
//! begun in one winter, an alliance joined in March 1999, talks with the European Union,
//! and a long eastern border that is soon to be the Union's own.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "POL",
    motto: "A new NATO member on the way to Brussels",
    limbs: ["Mines, Yards and Industry", "Church and Countryside", "Parliament and President", "West and East", "The Armed Forces"],
    trunk: [
        local("After the Transition", "Keep growth going ten years after the shift from a planned economy to a market economy.", &[]),
        local("Coal-Fired Power", "Maintain the coal power stations that supply nine tenths of the country's electricity.", &[]),
        local("Small Farm Support", "Help the two million family farms that grow fruit, vegetables and grain.", &[R::Group(G::Farmers, 4)]),
        local("Goods for Germany", "Produce windows, furniture and household goods for buyers across the western border.", &[R::Factory(Good::Consumer)]),
        local("The Round Table Legacy", "Honour the negotiated end of communist rule in 1989 as a basis for national unity.", &[R::Legitimacy(3)]),
        local("Sixteen New Provinces", "Complete the reform that replaced forty-nine small provinces with sixteen larger ones.", &[]),
        local("The Four Reforms", "Correct early problems in the reforms of schools, health care, pensions and provinces.", &[]),
        local("Neighbourly Relations", "Build stable ties with seven neighbours, most of them new states since 1990.", &[]),
        local("The Visegrád Group", "Cooperate with the Czech Republic, Slovakia and Hungary on common interests.", &[R::Region("europe", 3)]),
        local("Codes and Signals", "Build on a proud tradition of codebreaking with modern signals intelligence.", &[]),
        local("NATO Standards", "Adapt equipment and procedures from the Warsaw Pact era to the new alliance.", &[]),
        local("English for Officers", "Teach officers and sergeants the working language of the alliance.", &[]),
    ],
    late: LATE,
    own: &[
        focus("pol_2", ECO, "Restructure Heavy Industry", "factory", 160, "Close loss-making mines and pay miners who leave, easing the burden on the budget.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("pol_pits"), R::Gain(E::Income, 8), R::Gain(E::Cash, -30), R::Letter("pol_barbara", 200)]).lean(12),
        focus("pol_retrain", ECO, "Retrain the Miners", "student", 140, "Offer former miners courses and jobs in new trades.").all(&["pol_2"]).not(&["pol_keep_pits"])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Labour, 4), R::Gain(E::Cash, -18), R::Tech("clean_production")]).lean(8),
        focus("pol_keep_pits", ECO, "Keep the Mines Open", "hammer", 90, "Subsidise coal to protect jobs and energy supply, at the cost of other industries.").all(&["pol_2"]).not(&["pol_retrain"])
            .gives(&[R::Factory(Good::Coal), R::Group(G::Labour, 9), R::Gain(E::Income, -5), R::Gain(E::EnergyCapacity, 5), R::Group(G::Business, -5)]),
        focus("pol_zones", ECO, "Special Economic Zones", "car", 170, "Attract foreign car makers to mining regions with tax relief and new sites.").any(&["pol_retrain", "pol_keep_pits"])
            .gives(&[R::Factory(Good::Vehicles), R::Factory(Good::Machinery), R::Group(G::Business, 5)]).lean(10),
        focus("pol_save_yards", ECO, "Save the Gdańsk Shipyard", "anchor_simple", 130, "Support the shipyard where the Solidarity movement began in 1980.").all(&["export_offensive"]).not(&["pol_sell_yards"])
            .gives(&[R::Factory(Good::Machinery), R::Group(G::Labour, 7), R::Gain(E::Cash, -28), R::Legitimacy(3)]),
        focus("pol_sell_yards", ECO, "Privatise the Shipyards", "sailboat", 130, "Sell the yards to investors who build yachts, although many workers will lose their jobs.").all(&["export_offensive"]).not(&["pol_save_yards"])
            .gives(&[R::Gain(E::Cash, 30), R::Factory(Good::Consumer), R::Group(G::Labour, -7), R::Gain(E::Income, 4)]),
        focus("pol_motorway", ECO, "National Motorways", "path", 200, "Join the scattered sections of motorway into a connected network.").any(&["pol_zones", "export_offensive"])
            .gives(&[R::Project("motorway_ring"), R::Tech("container_logistics"), R::Gain(E::Income, 5), R::Gain(E::Cash, -30)]).lean(8),
        focus("pol_aircraft", ECO, "Aviation Valley", "airplane", 170, "Support aircraft and component makers in the south-east.").any(&["pol_zones", "pol_motorway"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Electronics), R::Tech("computer_aided_design")]),
        mission("pol_sofa", ECO, "Furniture Export Drive", "house", "Sell more consumer goods than you buy, with an industry level of twenty-six.").all(&["export_offensive"])
            .needs(&[C::Exports(Good::Consumer), C::Industry(Good::Consumer, 26)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),

        focus("pol_jobs", SOC, "Reduce Unemployment", "briefcase", 150, "Fund job programmes while one worker in seven is without work.").all(&["social_contract"])
            .gives(&[R::EndSpirit("pol_queue"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -22), R::Unrest(-4)]).lean(12),
        focus("pol_family_farm", SOC, "Protect Family Farms", "tractor", 120, "Preserve small farms with subsidies and secure land titles.").all(&["harvest_guarantee"]).not(&["pol_large_farm"])
            .gives(&[R::Law(S::LandReform), R::Group(G::Farmers, 9), R::Gain(E::Income, -4), R::Unrest(-4)]),
        focus("pol_large_farm", SOC, "Larger Modern Farms", "tractor", 150, "Combine small plots into efficient farms, against the wishes of many owners.").all(&["harvest_guarantee"]).not(&["pol_family_farm"])
            .gives(&[R::Factory(Good::Grain), R::Gain(E::FoodCapacity, 7), R::Group(G::Farmers, -7), R::Tech("precision_farming")]),
        focus("pol_open_files", SOC, "Open the Security Files", "file_text", 130, "Let citizens read the records that the communist secret police kept on them.").all(&["social_contract"]).not(&["pol_thick_line"])
            .gives(&[R::Legitimacy(6), R::Group(G::Civic, 5), R::Wing(Wing::OldGuard, -5), R::Unrest(4)]).lean(4),
        focus("pol_thick_line", SOC, "Draw a Line under the Past", "minus", 80, "Leave the old files closed for the sake of stability, although the Church objects.").all(&["social_contract"]).not(&["pol_open_files"])
            .gives(&[R::Unrest(-5), R::Group(G::CivilService, 5), R::Group(G::Faith, -5), R::Gain(E::LegislativeSupport, 4)]),
        focus("pol_schools", SOC, "Lower Secondary Schools", "graduation", 160, "Keep pupils of all abilities together for one more year to raise overall results.").any(&["pol_open_files", "pol_thick_line"])
            .gives(&[R::Tech("open_universities"), R::Gain(E::Research, 3), R::Group(G::Professionals, 5)]).lean(6),
        focus("pol_clinic", SOC, "Better Health Care", "first_aid", 150, "Fund public clinics to shorten the long wait for specialist treatment.").any(&["pol_jobs", "pol_schools"])
            .gives(&[R::Law(S::NationalHealth), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5), R::Group(G::CivilService, 4)]),
        focus("pol_pulpit", SOC, "Church and Family Values", "church", 90, "Work with the Church on family policy, against criticism from civic groups.").any(&["pol_family_farm", "pol_thick_line"])
            .gives(&[R::Law(S::TraditionalFamily), R::Group(G::Faith, 9), R::Party(6), R::Group(G::Civic, -6)]),

        focus("pol_two_keys", STA, "President and Premier", "key", 120, "Agree on common priorities to avoid vetoes between the two offices.").all(&["open_government"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 7), R::Gain(E::Administration, 3), R::Legitimacy(2)]).lean(6),
        focus("pol_provinces", STA, "Budgets for the Provinces", "map_pin", 150, "Give the sixteen provinces money and powers of their own.").all(&["civil_service"]).not(&["pol_warsaw_hand"])
            .gives(&[R::Law(S::FederalStates), R::Gain(E::Production, 1), R::Unrest(-3), R::Group(G::CivilService, -4)]).lean(4),
        focus("pol_warsaw_hand", STA, "Central Control", "hand_fist", 130, "Place the provinces under governors who are appointed in Warsaw.").all(&["civil_service"]).not(&["pol_provinces"])
            .gives(&[R::Law(S::AppointedGovernors), R::Gain(E::Administration, 5), R::Party(7), R::Group(G::Civic, -5)]),
        focus("pol_watchdog", STA, "Anti-Corruption Bureau", "detective", 140, "Create an independent service to investigate fraud and bribery in public office.").all(&["open_government"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(5), R::Service(B::CounterIntelligence, 1), R::Party(-4)]).lean(5),
        focus("pol_uniform_news", STA, "Martial Law", "television", 45, "Replace civilian government with military rule and close the free press.").open(&[C::Unelected])
            .gives(&[R::Spirit("pol_curfew"), R::Law(S::SecretPolice), R::World(-7), R::Unrest(7), R::Loyalty(6)]).lean(-10),
        focus("pol_table_again", STA, "A New Round Table", "users_four", 90, "Negotiate with the opposition and restore parliamentary democracy.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 9), R::World(8), R::Group(G::Labour, 5)]).lean(20),

        focus("pol_1", WOR, "European Law Reform", "flag", 160, "Adapt national laws to the rules of the European Union.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Administration, 4), R::Toward("DEU", 4), R::Toward("FRA", 3), R::Gain(E::EnvoyEffect, 5)]).lean(14),
        focus("pol_full_speed", WOR, "Rapid Accession", "train", 150, "Close negotiations quickly and join early, even on less favourable terms for farmers.").all(&["pol_1"]).not(&["pol_hard_bargain"])
            .gives(&[R::JoinOrg("eu"), R::Toward("DEU", 6), R::Gain(E::Income, 5), R::Group(G::Farmers, -7)]).lean(10),
        focus("pol_hard_bargain", WOR, "Hard Bargaining", "scales", 160, "Hold out for better farm quotas and funds, at the expense of goodwill in Paris and Berlin.").all(&["pol_1"]).not(&["pol_full_speed"])
            .gives(&[R::JoinOrg("eu"), R::Gain(E::Cash, 30), R::Group(G::Farmers, 7), R::Party(6), R::Toward("FRA", -5), R::Toward("DEU", -3)]).lean(6),
        focus("pol_atlantic", WOR, "Alliance with Washington", "handshake", 130, "Seek American bases and arms as the main guarantee of security.").all(&["summit_circuit"]).not(&["pol_weimar"])
            .gives(&[R::Toward("USA", 9), R::Treaty("USA", D::Arms, D::Basing), R::Toward("RUS", -6), R::Toward("FRA", -4), R::Gain(E::Readiness, 4)]),
        focus("pol_weimar", WOR, "The Weimar Triangle", "users_three", 140, "Coordinate European policy with Germany and France.").all(&["summit_circuit"]).not(&["pol_atlantic"])
            .gives(&[R::Toward("FRA", 7), R::Toward("DEU", 7), R::Cohesion(6), R::Gain(E::Prestige, 4)]).lean(4),
        focus("pol_3", WOR, "An Active Eastern Policy", "compass", 150, "Support contacts with Ukraine, Lithuania and Belarus.").all(&["foreign_service"])
            .gives(&[R::Toward("UKR", 9), R::Foothold("LTU", 7), R::Foothold("BLR", 6), R::Gain(E::Prestige, 3)]).lean(12),
        focus("pol_radio_minsk", WOR, "Broadcasts to Belarus", "broadcast", 130, "Fund independent radio for listeners in Belarus, against protest from Moscow.").all(&["pol_3"])
            .gives(&[R::Foothold("BLR", 14), R::Toward("RUS", -6), R::Gain(E::Covert, 6)]),
        focus("pol_advocate", WOR, "Support Ukraine in Europe", "gavel", 140, "Argue in Brussels for closer ties between Ukraine and the European Union.").any(&["pol_full_speed", "pol_hard_bargain", "pol_radio_minsk"])
            .gives(&[R::Toward("UKR", 10), R::Offer("UKR", Pact::Trade), R::Toward("RUS", -4), R::Gain(E::InfluenceGain, 4)]).lean(6),
        mission("pol_four_crowns", WOR, "Leader of Central Europe", "crown_simple", "Hold three states of Europe in the sphere.").all(&["summit_circuit"])
            .needs(&[C::Region("europe", 3)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 5), R::Region("europe", 3)]),

        focus("pol_professionals", ARM, "End Conscription", "t_shirt", 150, "Replace compulsory service with a smaller force of professional soldiers.").all(&["force_review"]).not(&["pol_reserve"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 4), R::Gain(E::Army, -4), R::Gain(E::Approval, 3)]).lean(5),
        focus("pol_reserve", ARM, "Territorial Defence", "users", 120, "Train reservists in every district to defend their own region.").all(&["force_review"]).not(&["pol_professionals"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 8), R::Doctrine(Doctrine::Depth), R::Gain(E::Income, -4)]),
        focus("pol_fighters", ARM, "New Fighter Aircraft", "airplane", 190, "Replace old Soviet jets with forty-eight modern multi-role fighters.").all(&["joint_command"])
            .gives(&[R::Gain(E::Air, 12), R::Gain(E::Cash, -35), R::Toward("USA", 5), R::Gain(E::Readiness, 4)]).lean(4),
        focus("pol_battalion", ARM, "Polish-Ukrainian Battalion", "handshake", 130, "Deploy a joint peacekeeping battalion in Kosovo.").any(&["pol_professionals", "pol_reserve"])
            .gives(&[R::Commander, R::Toward("UKR", 6), R::Heat(F::Balkans, -6), R::Gain(E::Army, 4)]).lean(6),
    ],
    spirits: &[
        spirit("pol_pits", "Loss-Making Mines", "hammer", "State support for unprofitable coal mines weighs on the budget and on industry.", &[(E::Income, -7), (E::Production, -1)], End::Open).opening(),
        spirit("pol_queue", "High Unemployment", "users", "The economy is growing, but one worker in seven cannot find a job.", &[(E::PublicMood, -2), (E::InfluenceGain, -3)], End::Open).opening(),
        spirit("pol_curfew", "Life Under Martial Law", "clock", "Curfews, censorship and opened letters restrict everyday life.", &[(E::Covert, 10), (E::PublicMood, -4), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("pol_barbara", "A Closed Mining Town", "Miners from a closed pit have invited you to their patron saint's day. They have sent a list of forty-one former colleagues who are still without work, and they ask for practical help.", &[
            ("Attend and offer new jobs", &[R::Gain(E::Cash, -12), R::Group(G::Labour, 7), R::Gain(E::Approval, 4)]),
            ("Send your regards", &[R::Group(G::Labour, -5), R::Gain(E::Income, 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("pol_home_again", SOC, "Bring Emigrants Home", "suitcase", 170, "Offer tax relief and good jobs to Poles who left to work abroad.").any(&["pol_jobs", "pol_schools"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Professionals, 6), R::Tech("cloud_platforms"), R::Gain(E::Cash, -20)]),
        focus("pol_five_hundred", SOC, "Monthly Child Benefit", "hand_coins", 110, "Pay families a monthly sum for each child, a popular but expensive measure.").any(&["pol_jobs", "pol_pulpit"]).not(&["pol_dull_budget"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::FamilyLeave), R::Party(12), R::Gain(E::PublicMood, 2), R::Gain(E::Income, -9)]),
        focus("pol_dull_budget", ECO, "A Cautious Budget", "receipt", 130, "Keep spending under control to protect growth in a difficult international climate.").any(&["pol_zones", "pol_motorway"]).not(&["pol_five_hundred"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 4), R::Gain(E::Approval, -4)]),
        focus("pol_robes_stand", STA, "Protect Independent Courts", "scales", 120, "Guarantee that courts can rule against the government.").any(&["pol_two_keys", "pol_watchdog"]).not(&["pol_robes_bend"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(7), R::Toward("DEU", 4), R::Party(-5)]).lean(6),
        focus("pol_robes_bend", STA, "Replace Senior Judges", "gavel", 90, "Retire independent judges early and appoint loyal ones, against European criticism.").any(&["pol_warsaw_hand", "pol_pulpit"]).not(&["pol_robes_stand"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::LoyalCourts), R::Gain(E::Administration, 4), R::Legitimacy(-7), R::Toward("DEU", -6), R::Toward("FRA", -6), R::Cohesion(-6)]).lean(-14),
        focus("pol_flank", ARM, "Defend the Eastern Flank", "shield_chevron", 180, "Strengthen forces along the narrow land link between Poland and Lithuania.").any(&["pol_fighters", "pol_battalion"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Army, 9), R::Tech("early_warning_radar"), R::Foothold("LTU", 8), R::Foothold("EST", 5), R::Gain(E::Cash, -30)]).lean(8),
        focus("pol_chimneys", ECO, "Clean Air Programme", "wind", 160, "Replace old coal stoves and build wind farms to reduce winter smog.").any(&["pol_retrain", "pol_clinic"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CleanAir), R::Tech("wind_farms"), R::Gain(E::PublicMood, 1), R::Group(G::Labour, -4)]),
        focus("pol_atom", ECO, "A First Nuclear Plant", "nuclear_plant", 210, "Revive plans for a reactor on the Baltic coast after the first project was cancelled in 1990.").any(&["energy_security", "pol_keep_pits"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("advanced_reactors"), R::Gain(E::EnergyCapacity, 9), R::Gain(E::Cash, -45), R::Toward("USA", 3)]),
        focus("pol_twenty", WOR, "A Leading Economy", "trophy", 200, "Seek a place among the world's twenty largest economies.").any(&["pol_dull_budget", "pol_advocate", "pol_home_again"]).needs(&[C::Year(2021), C::Finished(22)])
            .gives(&[R::Spirit("pol_golden_age"), R::Gain(E::Prestige, 8), R::Legitimacy(6)]),
    ],
    spirits: &[
        spirit("pol_golden_age", "A Period of Prosperity", "star", "Long years of growth and peace have raised living standards.", &[(E::Income, 9), (E::PublicMood, 2)], End::Years(12)),
    ],
    letters: &[],
};
