//! The late generation of every plan, from about 2010 to the middle of the 2020s.
//!
//! These questions face the grandchildren of the opening year: who looks after the old,
//! who owns the thinking machines, where the power comes from, whom to trust. Nothing
//! here retells events; names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const USA: FocusLate = FocusLate {
    focuses: &[
        focus("usa_break_up", ECO, "Break Up the Giants", "hammer", 180, "Five companies know what you had for breakfast. Two is plenty.").any(&["usa_wall_street", "usa_moonshot"]).not(&["usa_let_run"]).needs(&[C::Year(2013)])
            .gives(&[R::Group(G::Business, -8), R::Group(G::Professionals, 5), R::Party(12), R::Spirit("usa_garage")]),
        focus("usa_let_run", ECO, "Let the Giants Run", "robot", 170, "They are big, they are rude, and they are ours.").any(&["usa_wall_street", "usa_moonshot"]).not(&["usa_break_up"]).needs(&[C::Year(2013)])
            .gives(&[R::Tech("machine_learning"), R::Gain(E::Income, 9), R::Group(G::Labour, -5), R::Group(G::Business, 6)]),
        focus("usa_rust_belt", ECO, "The Lights Back On", "factory", 200, "The mill has been a museum, a casino and a car park. Try a mill.").any(&["usa_break_up", "usa_let_run"]).needs(&[C::Year(2016)])
            .gives(&[R::Factory(Good::Steel), R::Method(Good::Steel, PlantMethod::Clean), R::Group(G::Labour, 8), R::Gain(E::Cash, -35)]),
        focus("usa_painkillers", SOC, "The White Bottle", "pill", 170, "It began with a sore back and a kind doctor. Whole counties have not woken up.").any(&["usa_health", "usa_own_feet"]).needs(&[C::Year(2012)])
            .gives(&[R::Gain(E::Approval, 5), R::Legitimacy(4), R::Group(G::Business, -3), R::Gain(E::Cash, -20)]),
        focus("usa_old_roads", ECO, "Fix the Bridges", "wrench", 200, "Every engineer in the country has a favourite bridge that should not be standing.").any(&["usa_tax_cut", "usa_lockbox"]).needs(&[C::Year(2014)])
            .gives(&[R::Project("power_spine"), R::Gain(E::Production, 2), R::Group(G::Labour, 5), R::Gain(E::Cash, -45)]),
        focus("usa_old_friends", WOR, "The Old Friends' Club", "users_four", 180, "Call the allies one by one. Begin with an apology or a bill, as preferred.").any(&["usa_pacific", "usa_engage"]).not(&["usa_pay_up"]).needs(&[C::Year(2018)])
            .gives(&[R::Toward("GBR", 6), R::Toward("DEU", 6), R::Toward("JPN", 6), R::Gain(E::Cash, -20), R::Cohesion(6)]).lean(4),
        focus("usa_pay_up", WOR, "Send the Allies the Bill", "receipt", 150, "Protection, itemised, with tax.").any(&["usa_pacific", "usa_come_home"]).not(&["usa_old_friends"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Cash, 60), R::Toward("DEU", -8), R::Toward("JPN", -6), R::Toward("FRA", -6), R::Party(8)]).lean(-4),
        focus("usa_quarter_millennium", STA, "Two Hundred and Fifty Candles", "confetti", 210, "An old republic, by the standards of republics. Read the first page aloud again.").any(&["usa_old_friends", "usa_pay_up", "usa_rust_belt"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Gain(E::Prestige, 6), R::Legitimacy(8), R::Unrest(-8), R::Letter("usa_toast", 60)]),
    ],
    spirits: &[
        spirit("usa_garage", "Back to the Garage", "lightbulb", "Two students, one soldering iron and no lawyers, yet.", &[(E::Research, 5), (E::Income, 6)], End::Years(15)),
    ],
    letters: &[
        letter("usa_toast", "A Toast for the Birthday", "Two speeches lie on the desk for the anniversary. One lists what was achieved. The other lists what was promised.", &[
            ("Read what was achieved", &[R::Gain(E::Prestige, 4), R::Gain(E::Approval, 3)]),
            ("Read what was promised", &[R::Legitimacy(6), R::Group(G::Civic, 6), R::Party(-5)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const GBR: FocusLate = FocusLate {
    focuses: &[
        focus("gbr_build_homes", SOC, "A Million Front Doors", "house", 200, "Everybody wants houses built, a little further away.").any(&["gbr_hospitals", "gbr_borders"]).not(&["gbr_green_belt"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("gbr_front_doors"), R::Group(G::Labour, 6), R::Group(G::Farmers, -5), R::Gain(E::Cash, -35)]),
        focus("gbr_green_belt", SOC, "Not in This Meadow", "tree", 130, "The meadow has a committee, a newsletter and one very rare newt.").any(&["gbr_hospitals", "gbr_borders"]).not(&["gbr_build_homes"]).needs(&[C::Year(2012)])
            .gives(&[R::Group(G::Farmers, 7), R::Party(10), R::Group(G::Professionals, -4), R::Law(S::CleanAir)]),
        focus("gbr_high_street", ECO, "The Last Shop on the High Street", "storefront", 160, "A vape shop, a betting shop, and a sign about regeneration.").any(&["gbr_build_homes", "gbr_green_belt"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Approval, 5), R::Group(G::Business, 4), R::Unrest(-4), R::Gain(E::Cash, -20)]),
        focus("gbr_battery", ECO, "The Battery Town", "engine", 200, "A coalfield, a gigantic shed, and jobs that do not make you cough.").any(&["gbr_offshore_wind", "gbr_science"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("grid_batteries"), R::Factory(Good::Vehicles), R::Group(G::Labour, 5)]),
        focus("gbr_second_chamber", STA, "Reupholster the Red Benches", "bank", 180, "Eight hundred members, four hundred seats and an excellent lunch.").any(&["gbr_devolution", "gbr_strong_centre"]).open(&[C::Elected]).needs(&[C::Year(2011)])
            .gives(&[R::Legitimacy(7), R::Group(G::CivilService, -4), R::Wing(Wing::Reform, 6)]),
        focus("gbr_two_seas", WOR, "Tilt to Two Oceans", "sailboat", 190, "One carrier, two oceans and a rota.").all(&["gbr_carriers"]).not(&["gbr_home_waters"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("JPN", 7), R::Toward("IND", 6), R::Toward("CHN", -6), R::Region("southeast_asia", 3), R::Gain(E::Navy, 5)]),
        focus("gbr_home_waters", WOR, "Mind the Home Waters", "anchor", 170, "Something is loitering above the cables. It says it is a fishing boat.").any(&["gbr_carriers", "gbr_quiet_service"]).not(&["gbr_two_seas"]).needs(&[C::Year(2019)])
            .gives(&[R::Service(B::Signals, 1), R::Gain(E::Navy, 7), R::Region("europe", 3), R::Toward("RUS", -4)]),
        focus("gbr_wider_union", STA, "A Looser Knot", "arrows_merge", 210, "Four countries, one passport, and a seating plan that took nine years.").any(&["gbr_two_seas", "gbr_home_waters", "gbr_second_chamber"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Unrest(-8), R::Legitimacy(8), R::Gain(E::Approval, 5), R::Foothold("IRL", 6)]),
    ],
    spirits: &[
        spirit("gbr_front_doors", "A Key of One's Own", "key", "The kettle is unpacked first.", &[(E::PublicMood, 1), (E::Production, 2)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const FRA: FocusLate = FocusLate {
    focuses: &[
        focus("fra_roundabouts", SOC, "Come and Talk at the Roundabout", "chats", 160, "They want cheaper diesel, a doctor and someone to listen. Start with listening.").any(&["fra_pensions", "fra_suburbs"]).not(&["fra_hold_line"]).needs(&[C::Year(2013)])
            .gives(&[R::Unrest(-9), R::Legitimacy(6), R::Gain(E::Cash, -30), R::Group(G::Professionals, 3)]),
        focus("fra_hold_line", SOC, "The Republic Does Not Yield", "shield_warning", 130, "The avenue is cleared by six. The glaziers are busy until spring.").any(&["fra_pensions", "fra_firm_hand"]).not(&["fra_roundabouts"]).needs(&[C::Year(2013)])
            .gives(&[R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Unrest(6), R::Gain(E::Approval, -4)]),
        focus("fra_village_doctor", SOC, "A Doctor in Every Canton", "first_aid", 180, "The last one retired in June. The waiting room still has her magazines.").any(&["fra_roundabouts", "fra_hold_line"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("telemedicine"), R::Gain(E::Approval, 5), R::Group(G::Farmers, 5), R::Gain(E::Cash, -25)]),
        focus("fra_hydrogen", ECO, "Steel Without Smoke", "leaf", 200, "The furnace at Dunkirk learns to breathe out steam.").any(&["fra_new_reactors", "fra_sun"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("green_hydrogen"), R::Method(Good::Steel, PlantMethod::Clean), R::Group(G::Labour, 4)]),
        focus("fra_wine", ECO, "The Harvest in August", "plant", 170, "Grandfather picked in October. The vines have moved the holidays.").all(&["harvest_guarantee"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("drip_irrigation"), R::Group(G::Farmers, 7), R::Spirit("fra_terroir")]),
        focus("fra_brussels_core", WOR, "A Smaller, Faster Europe", "gauge", 190, "Those who want more, go ahead. The others keep the canteen.").any(&["fra_euro_army", "fra_middle_sea"]).not(&["fra_nations"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("DEU", 8), R::Cohesion(8), R::Region("europe", 4), R::Group(G::Farmers, -3)]).lean(3),
        focus("fra_nations", WOR, "A Europe of Nations", "flag", 170, "Friendly, loose, and home in time for dinner.").any(&["fra_gaullist", "fra_mediator"]).not(&["fra_brussels_core"]).needs(&[C::Year(2019)])
            .gives(&[R::Party(14), R::Toward("GBR", 5), R::Toward("DEU", -6), R::Cohesion(-6), R::Gain(E::Prestige, 4)]),
        focus("fra_cathedral", STA, "Restoration of the Cathedrals", "church", 210, "Fund a national programme of repairs to the cathedrals and train the masons and carpenters it needs.").any(&["fra_brussels_core", "fra_nations"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Approval, 5), R::Group(G::Faith, 6), R::Legitimacy(5)]),
    ],
    spirits: &[
        spirit("fra_terroir", "The Stubborn Vineyard", "plant", "It tastes different. Nobody will admit that it tastes better.", &[(E::Income, 7), (E::PublicMood, 1)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const DEU: FocusLate = FocusLate {
    focuses: &[
        focus("deu_welcome", SOC, "Open Reception of Refugees", "door_open", 160, "A state in the wider neighbourhood is in disorder. Admit those who flee it and pay for housing and language courses.").any(&["deu_new_germans", "deu_schools"]).not(&["deu_quota"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)])
            .gives(&[R::World(3), R::Spirit("deu_arrivals"), R::Unrest(5), R::Party(-10)]),
        focus("deu_quota", SOC, "Annual Limit on Asylum", "barricade", 140, "A state in the wider neighbourhood is in disorder. Set an annual limit on asylum and tighten border controls.").any(&["deu_leitkultur", "deu_schools"]).not(&["deu_welcome"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)])
            .gives(&[R::Law(S::ClosedBorders), R::Party(10), R::World(-3), R::Group(G::Civic, -6)]),
        focus("deu_trains", ECO, "The Punctual Train", "train", 200, "Today it arrives in reverse order, without carriage seven.").any(&["deu_solidarity", "deu_factory_four"]).needs(&[C::Year(2016)])
            .gives(&[R::Project("rail_network"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -40)]),
        focus("deu_last_pit", ECO, "The Last Shift Underground", "hard_hat", 170, "The miners hand the final lump of coal to the head of state. He does not know where to put it.").all(&["deu_2"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::GreenTransition), R::Group(G::Labour, -5), R::Group(G::Civic, 6), R::Tech("wind_farms")]),
        focus("deu_electric", ECO, "The Car That Hums", "engine", 200, "A hundred years of perfect pistons, and now a milk float.").any(&["deu_hidden", "deu_factory_four"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electric_vehicles"), R::Method(Good::Vehicles, PlantMethod::Automated), R::Group(G::Labour, -4), R::Gain(E::Income, 6)]),
        focus("deu_east_shop", WOR, "Every Customer Is a Friend", "package", 170, "The order book is in Chinese. The conscience is in German.").any(&["deu_surplus", "deu_ostpolitik"]).not(&["deu_fewer_eggs"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("CHN", 9), R::Toward("USA", -6), R::Gain(E::Income, 8), R::Group(G::Business, 5)]),
        focus("deu_fewer_eggs", WOR, "Not All Eggs in One Harbour", "arrows_left_right", 180, "Buy a little dearer, sleep a little better.").any(&["deu_surplus", "deu_east"]).not(&["deu_east_shop"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("IND", 7), R::Toward("JPN", 6), R::Toward("CHN", -5), R::Tech("strong_encryption"), R::Gain(E::Cash, -25)]),
        focus("deu_middle_age", STA, "A Country at Ease", "tree", 210, "Not the biggest, not the loudest. The neighbours come for the weekend.").any(&["deu_east_shop", "deu_fewer_eggs", "deu_trains"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Legitimacy(6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("deu_arrivals", "A Million Arrivals", "suitcase", "The language class starts with the word for 'form'.", &[(E::Production, 3), (E::PublicMood, -1)], End::Years(10)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const RUS: FocusLate = FocusLate {
    focuses: &[
        focus("rus_digital", STA, "Everything on One Screen", "device_mobile", 160, "Passport, tax and fishing licence in four minutes. The queue misses itself.").any(&["rus_managed", "rus_rule_law", "civil_service"]).needs(&[C::Year(2011)])
            .gives(&[R::Tech("electronic_government"), R::Group(G::CivilService, 4), R::Gain(E::Approval, 4)]),
        focus("rus_own_network", STA, "A Network of Our Own", "wifi_high", 170, "The whole world is one click away. The click is under review.").all(&["rus_digital"]).open(&[C::Unelected]).not(&["rus_open_network"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::LicensedPress), R::Service(B::Signals, 1), R::Group(G::Professionals, -7), R::Legitimacy(-3)]),
        focus("rus_open_network", STA, "Leave the Line Open", "broadcast", 150, "Let them argue. It is cheaper than guessing what they think.").all(&["rus_digital"]).not(&["rus_own_network"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::FreePress), R::Group(G::Professionals, 8), R::Gain(E::Research, 3), R::Group(G::Security, -5)]),
        focus("rus_grain", ECO, "Bread for the World", "grains", 190, "The country that once queued for bread now sells it to forty others.").all(&["rus_open_fields"]).needs(&[C::Year(2012)])
            .gives(&[R::Factory(Good::Grain), R::Region("north_africa", 4), R::Spirit("rus_breadbasket")]),
        focus("rus_villages", SOC, "The Village with the Lights On", "house", 180, "Twenty thousand villages have no inhabitants. This one has nine, and a bus.").any(&["rus_mothers", "rus_pensions"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Approval, 5), R::Group(G::Farmers, 6), R::Gain(E::Cash, -25)]),
        focus("rus_after_oil", ECO, "Life After the Barrel", "gear_six", 210, "The minister explains it with a chart. The chart ends in a question mark.").any(&["rus_fund", "rus_import_swap", "rus_silicon_forest"]).not(&["rus_last_barrel"]).needs(&[C::Year(2019)])
            .gives(&[R::Factory(Good::Machinery), R::Tech("advanced_alloys"), R::Gain(E::Cash, -45), R::Group(G::Professionals, 5)]),
        focus("rus_last_barrel", ECO, "To the Last Barrel", "gas_pump", 170, "If the world is going to stop buying, sell faster.").any(&["rus_fund", "rus_tycoons"]).not(&["rus_after_oil"]).needs(&[C::Year(2019)])
            .gives(&[R::Factory(Good::Oil), R::Gain(E::Cash, 60), R::Group(G::Business, 6), R::World(-2)]),
        focus("rus_quiet_house", WOR, "Good Fences, Open Gates", "peace", 210, "Fourteen neighbours. Ask each what would let them sleep, and write it down.").any(&["rus_after_oil", "rus_last_barrel", "rus_partner"]).needs(&[C::Year(2023), C::Peace, C::Finished(22)])
            .gives(&[R::World(6), R::Infamy(-10), R::Heat(F::Caucasus, -12), R::Region("europe", 3), R::Group(G::Security, -4)]),
    ],
    spirits: &[
        spirit("rus_breadbasket", "The Black Earth Pays", "grains", "The combine drives itself. The farmer still talks to it.", &[(E::Income, 9), (E::EnvoyEffect, 4)], End::While(C::Exports(Good::Grain))),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const CHN: FocusLate = FocusLate {
    focuses: &[
        focus("chn_ghost_towers", ECO, "Towers Without Tenants", "buildings", 180, "Eighty floors, one night watchman, and a very good view of eighty more.").any(&["chn_movers", "chn_champions"]).not(&["chn_build_on"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Income, -6), R::Legitimacy(5), R::Group(G::Business, -5), R::Unrest(-3)]),
        focus("chn_build_on", ECO, "Keep the Cranes Turning", "wrench", 160, "If the cranes stop, someone will ask what they were for.").any(&["chn_movers", "chn_champions"]).not(&["chn_ghost_towers"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Steel), R::Gain(E::Cash, -50), R::Group(G::Labour, 5), R::Spirit("chn_concrete")]),
        focus("chn_electric_streets", ECO, "The Silent Rush Hour", "engine", 190, "Ten million scooters and you can hear a sparrow.").all(&["chn_blue_sky"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("electric_vehicles"), R::Factory(Good::Vehicles), R::Gain(E::Approval, 4)]),
        focus("chn_grandparents", SOC, "Four Grandparents, One Child", "heart", 200, "One young woman, two parents, four grandparents, and a telephone that never stops.").any(&["chn_second_child", "chn_household"]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::SocialInsurance), R::Tech("care_robotics"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -40)]),
        focus("chn_last_poor", SOC, "The Last Poor Village", "mountains", 190, "The road took four years. Before that, the ladder.").all(&["chn_villages"]).needs(&[C::Year(2017)])
            .gives(&[R::Gain(E::Approval, 7), R::Gain(E::Prestige, 5), R::Group(G::Farmers, 7), R::Gain(E::Cash, -30)]),
        focus("chn_two_markets", ECO, "Two Circles", "swap", 180, "Sell to the world if it buys. Sell to ourselves if it does not.").all(&["chn_made_here"]).not(&["chn_open_gate"]).needs(&[C::Year(2020)])
            .gives(&[R::Law(S::SelfReliance), R::Tech("many_core_processors"), R::Toward("USA", -6), R::Group(G::Business, -4)]).lean(4),
        focus("chn_open_gate", ECO, "Open the Gate Wider", "door_open", 170, "The wall was always better at keeping things in.").any(&["chn_private", "chn_made_here"]).not(&["chn_two_markets"]).needs(&[C::Year(2020)])
            .gives(&[R::Law(S::OpenTrade), R::Toward("USA", 6), R::Toward("DEU", 6), R::Toward("JPN", 5), R::Wing(Wing::Reform, 5)]),
        focus("chn_moderate", STA, "A Good Enough Life", "smiley", 210, "The old books promise a modest comfort for all. Count again who has it.").any(&["chn_two_markets", "chn_open_gate"]).needs(&[C::Year(2023), C::Finished(26)])
            .gives(&[R::Gain(E::Approval, 6), R::Legitimacy(7), R::Unrest(-8), R::World(2)]),
    ],
    spirits: &[
        spirit("chn_concrete", "More Concrete", "stack", "In three years the country pours what others poured in a century.", &[(E::Production, 4), (E::Income, -6)], End::Years(8)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const IND: FocusLate = FocusLate {
    focuses: &[
        focus("ind_farm_laws", ECO, "Open the Grain Market", "tractor", 170, "The reform fits on six pages. The tractors fill sixty miles.").all(&["harvest_guarantee"]).not(&["ind_fair_price"]).needs(&[C::Year(2015)])
            .gives(&[R::Gain(E::Income, 9), R::Group(G::Farmers, -10), R::Unrest(7), R::Tech("precision_farming")]),
        focus("ind_fair_price", ECO, "A Price You Can Live On", "hand_coins", 160, "The state buys the wheat, stores the wheat, and feeds a number of mice.").all(&["harvest_guarantee"]).not(&["ind_farm_laws"]).needs(&[C::Year(2015)])
            .gives(&[R::Group(G::Farmers, 10), R::Gain(E::FoodCapacity, 4), R::Gain(E::Income, -7), R::Party(10)]),
        focus("ind_toilets", SOC, "A Door That Locks", "drop", 170, "A hundred million small brick rooms. Girls stay in school because of them.").any(&["ind_schools", "ind_vaccines"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::Approval, 7), R::Group(G::Civic, 5), R::Gain(E::Cash, -30)]),
        focus("ind_rivers", ECO, "Mother River, Mind the Pipes", "waves", 190, "Holy at the source, less so after the tanneries.").any(&["ind_sun_deserts", "ind_swadeshi"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CleanAir), R::Project("desalination_works"), R::Group(G::Faith, 5), R::Group(G::Business, -4)]),
        focus("ind_payments", ECO, "Tea by Telephone", "device_mobile", 160, "The tea costs ten rupees. The tea seller has a code on his cart.").any(&["ind_identity", "ind_2"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("electronic_government"), R::Spirit("ind_code_cart"), R::Group(G::Business, 4)]),
        focus("ind_four_corners", WOR, "Four Corners of an Ocean", "compass", 180, "It is not an alliance. It has a logo, though.").any(&["ind_strategic_partner", "ind_ocean"]).not(&["ind_own_pole"]).needs(&[C::Year(2019)])
            .gives(&[R::Toward("USA", 8), R::Toward("JPN", 8), R::Toward("CHN", -7), R::Treaty("USA", D::Trade, D::Technology)]),
        focus("ind_own_pole", WOR, "Friend of All, Ally of None", "star", 180, "Oil from one, jets from another, lectures from neither.").any(&["ind_old_friend", "ind_voice_south"]).not(&["ind_four_corners"]).needs(&[C::Year(2019)])
            .gives(&[R::World(4), R::Toward("RUS", 5), R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 4)]).lean(5),
        focus("ind_hundred", STA, "On the Way to a Hundred", "hourglass", 210, "The republic will be a hundred in 2047. Someone in this class will run it.").any(&["ind_four_corners", "ind_own_pole"]).needs(&[C::Year(2022), C::Finished(24)])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 4), R::Legitimacy(6), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("ind_code_cart", "Every Cart a Bank", "device_mobile", "The beggar outside the temple also takes transfers.", &[(E::Income, 9), (E::PublicMood, 1)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const JPN: FocusLate = FocusLate {
    focuses: &[
        focus("jpn_go_home", SOC, "Please Go Home at Seven", "clock", 150, "The lights go out by themselves. Somebody has brought a torch.").any(&["jpn_women", "jpn_family"]).not(&["jpn_overtime"]).needs(&[C::Year(2013)])
            .gives(&[R::Group(G::Labour, 8), R::Group(G::Business, -4), R::Spirit("jpn_evenings")]),
        focus("jpn_overtime", SOC, "One More Hour for the Firm", "suitcase", 140, "The last train is full of people who will be on the first.").any(&["jpn_women", "jpn_family"]).not(&["jpn_go_home"]).needs(&[C::Year(2013)])
            .gives(&[R::Gain(E::Production, 3), R::Group(G::Business, 7), R::Group(G::Labour, -7), R::Gain(E::Approval, -3)]),
        focus("jpn_guests", ECO, "Forty Million Guests", "map_trifold", 170, "The temple has a queue, a one-way system and a polite man with a baton.").any(&["jpn_reform", "jpn_convoy"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 9), R::Toward("CHN", 4), R::World(2), R::Group(G::Civic, -3)]),
        focus("jpn_robot_farm", ECO, "Rice Without Farmers", "tractor", 180, "The average farmer is seventy. The new one is two and runs on batteries.").all(&["harvest_guarantee"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("precision_farming"), R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, 4)]),
        focus("jpn_next_chips", ECO, "The Smallest Factory", "cpu", 200, "The product is invisible, the building is not.").any(&["jpn_robots", "jpn_network"]).needs(&[C::Year(2018)])
            .gives(&[R::Factory(Good::Electronics), R::Tech("many_core_processors"), R::Gain(E::Cash, -45)]),
        focus("jpn_counterstrike", ARM, "A Longer Reach", "target", 190, "For seventy years the shield had no sword. The cabinet uses another word.").any(&["jpn_article", "jpn_shield"]).not(&["jpn_still_shield"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 6), R::Toward("CHN", -6), R::Toward("USA", 6), R::Group(G::Civic, -6)]),
        focus("jpn_still_shield", ARM, "Only Ever a Shield", "peace", 160, "The schoolchildren fold cranes. A thousand, as always.").any(&["jpn_shield", "jpn_blue_helmets"]).not(&["jpn_counterstrike"]).needs(&[C::Year(2020)])
            .gives(&[R::World(5), R::Group(G::Civic, 7), R::Infamy(-6), R::Tech("missile_defence")]),
        focus("jpn_fewer", STA, "Fewer, and Content", "smiley", 210, "The country shrinks by a town a week. It might do so beautifully.").any(&["jpn_empty_villages", "jpn_next_chips"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Tech("care_robotics"), R::Gain(E::Approval, 6), R::Legitimacy(6), R::Gain(E::Prestige, 4)]),
    ],
    spirits: &[
        spirit("jpn_evenings", "Evenings at Home", "house", "Fathers are introduced to their children.", &[(E::PublicMood, 2), (E::Production, -1)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const BRA: FocusLate = FocusLate {
    focuses: &[
        focus("bra_dry_city", SOC, "Water Security for São Paulo", "drop", 180, "São Paulo depends on a small number of reservoirs. Build new supply before a drought empties them.").any(&["bra_hill_schools", "bra_order"]).needs(&[C::Year(2014)])
            .gives(&[R::Project("desalination_works"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
        focus("bra_slim_state", ECO, "The Lighter State", "scales", 170, "The ministry of fisheries is closed. The fish have not commented.").any(&["bra_open_shop", "bra_clean_hands"]).not(&["bra_strong_state"]).needs(&[C::Year(2015)])
            .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 8), R::Group(G::CivilService, -7), R::Unrest(4)]),
        focus("bra_strong_state", ECO, "The State Lends a Hand", "hand_heart", 170, "It lends the hand first, and looks for the money afterwards.").any(&["bra_champions", "bra_1"]).not(&["bra_slim_state"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Machinery), R::Group(G::Labour, 7), R::Gain(E::Cash, -45), R::Party(8)]),
        focus("bra_pix", ECO, "Money at the Speed of Gossip", "device_mobile", 160, "The coconut seller has never seen a cheque and never will.").any(&["bra_slim_state", "bra_strong_state"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("electronic_government"), R::Spirit("bra_quick_money"), R::Group(G::Business, 4)]),
        focus("bra_nation_songs", SOC, "The First Peoples Decide", "users_three", 190, "Three hundred peoples were here before the map. Ask them where the road may go.").any(&["bra_forest", "bra_quotas"]).not(&["bra_through_road"]).needs(&[C::Year(2017)])
            .gives(&[R::Group(G::Civic, 9), R::World(4), R::Group(G::Farmers, -7), R::Legitimacy(4)]),
        focus("bra_through_road", ECO, "The Road Through", "path", 180, "Red earth, straight as a ruler. The birds go quiet for a mile on each side.").any(&["bra_frontier", "bra_agribusiness"]).not(&["bra_nation_songs"]).needs(&[C::Year(2017)])
            .gives(&[R::Factory(Good::Grain), R::Group(G::Farmers, 7), R::World(-5), R::Group(G::Civic, -7)]).lean(-3),
        focus("bra_green_fuel", ECO, "Fly on Sugar", "airplane", 200, "The aeroplane smells faintly of caramel.").any(&["bra_ethanol", "bra_nation_songs"]).needs(&[C::Year(2020)])
            .gives(&[R::Tech("green_hydrogen"), R::Gain(E::Income, 7), R::Region("latin_america", 3)]),
        focus("bra_two_centuries", STA, "Two Hundred Years of Tomorrow", "confetti", 210, "The country of the future celebrates its past, and is late for the parade.").any(&["bra_pix", "bra_green_fuel"]).needs(&[C::Year(2022), C::Finished(22)])
            .gives(&[R::Gain(E::Prestige, 7), R::Legitimacy(7), R::Gain(E::Approval, 4), R::Unrest(-6)]),
    ],
    spirits: &[
        spirit("bra_quick_money", "Paid Before You Sit Down", "device_mobile", "Even the ransom note accepts it.", &[(E::Income, 9), (E::PublicMood, 1)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const ZAF: FocusLate = FocusLate {
    focuses: &[
        focus("zaf_day_zero", SOC, "Water Security for Cape Town", "drop", 180, "Cape Town depends on winter rain stored in dams. Build desalination plants before a drought empties them.").any(&["zaf_grants", "harvest_guarantee"]).needs(&[C::Year(2015)])
            .gives(&[R::Project("desalination_works"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
        focus("zaf_free_study", SOC, "The Fees Must Fall", "student", 170, "The statue came down in April. The invoice took longer.").any(&["zaf_maths", "zaf_truth"]).not(&["zaf_pay_study"]).needs(&[C::Year(2014)])
            .gives(&[R::Law(S::OpenUniversities), R::Group(G::Professionals, 6), R::Gain(E::Income, -7), R::Unrest(-5)]),
        focus("zaf_pay_study", SOC, "Someone Has to Pay", "receipt", 140, "The vice-chancellor reads the figures through a megaphone.").any(&["zaf_maths", "zaf_open"]).not(&["zaf_free_study"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 30), R::Unrest(7), R::Group(G::Professionals, -4), R::Gain(E::Research, 3)]),
        focus("zaf_commission", STA, "The Judge with the Long List", "gavel", 190, "Four hundred days of hearings. The word 'saxophone' appears twice.").any(&["zaf_state_repair", "zaf_open_contest"]).open(&[C::Elected]).needs(&[C::Year(2016)])
            .gives(&[R::Legitimacy(10), R::Party(-14), R::Group(G::Business, 5), R::Letter("zaf_verdict", 120)]),
        focus("zaf_catalyst", ECO, "The Metal Everyone Needs", "atom", 200, "Without it, no clean engine. Under us, most of it.").any(&["zaf_metal_house", "zaf_beneficiate"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("green_hydrogen"), R::Factory(Good::Metals), R::Toward("DEU", 5), R::Toward("JPN", 5)]),
        focus("zaf_new_partners", STA, "Government of Eleven Keys", "arrows_merge", 180, "No party has half the votes. Every minister brings a deputy to watch him.").any(&["zaf_open_contest", "zaf_broad_church"]).open(&[C::Elected]).not(&["zaf_old_guard"]).needs(&[C::Year(2020)])
            .gives(&[R::Legitimacy(8), R::Wing(Wing::Reform, 6), R::Group(G::Business, 6), R::Party(-8)]),
        focus("zaf_old_guard", STA, "The Movement Stands Alone", "flag_banner", 160, "It has led since before most voters were born. It mentions this.").any(&["zaf_broad_church", "zaf_developmental"]).not(&["zaf_new_partners"]).needs(&[C::Year(2020)])
            .gives(&[R::Loyalty(9), R::Party(10), R::Wing(Wing::OldGuard, 6), R::Legitimacy(-5)]),
        focus("zaf_thirty", STA, "Children of the Long Queue", "users", 210, "They were born after the queue. They want to know what it was for.").any(&["zaf_new_partners", "zaf_old_guard", "zaf_catalyst"]).needs(&[C::Year(2023), C::Finished(22)])
            .gives(&[R::Spirit("zaf_born_free"), R::Unrest(-8), R::Gain(E::Approval, 5)]),
    ],
    spirits: &[
        spirit("zaf_born_free", "Born Free", "users_three", "Eleven languages in one group chat.", &[(E::PublicMood, 2), (E::Production, 2)], End::Years(15)),
    ],
    letters: &[
        letter("zaf_verdict", "Five Thousand Pages", "The judge has delivered. Some of the names in the index still have offices down the corridor.", &[
            ("Send it to the prosecutors", &[R::Legitimacy(7), R::Loyalty(-8), R::Party(-6)]),
            ("Thank the judge and form a committee", &[R::Loyalty(5), R::Legitimacy(-8), R::Unrest(5)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const SAU: FocusLate = FocusLate {
    focuses: &[
        focus("sau_price_water", ECO, "The Price of a Shower", "drop", 170, "Water here costs more to make than petrol, and is sold for less.").any(&["sau_sea_water", "sau_beyond"]).not(&["sau_keep_gifts"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Approval, -5), R::Group(G::Professionals, 3), R::Unrest(4)]),
        focus("sau_keep_gifts", ECO, "The Generous Hand", "hand_coins", 140, "Petrol cheap, bread cheap, questions few.").any(&["sau_sea_water", "sau_high_price"]).not(&["sau_price_water"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Approval, 6), R::Unrest(-7), R::Gain(E::Income, -9), R::Loyalty(5)]),
        focus("sau_stadium", SOC, "The Match on Friday", "trophy", 160, "The best players in the world, somewhat past their best, extremely well paid.").any(&["sau_cinema", "sau_scholars"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::Prestige, 6), R::Group(G::Faith, -4), R::Gain(E::Cash, -50), R::Gain(E::Approval, 4)]),
        focus("sau_guests_temple", SOC, "Ten Million Pilgrims", "users_three", 190, "Shade, water, trains and patience, for two million people walking in a circle.").any(&["sau_clergy", "sau_guest_hands"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("rail_network"), R::Group(G::Faith, 8), R::Region("southeast_asia", 3), R::Spirit("sau_hosts")]),
        focus("sau_rock_tombs", ECO, "The City in the Rock", "mountains", 180, "Two thousand years empty. Reservations are advised.").any(&["sau_beyond", "sau_stadium"]).needs(&[C::Year(2019)])
            .gives(&[R::Gain(E::Income, 8), R::World(2), R::Group(G::Business, 5)]),
        focus("sau_balance", WOR, "Three Chairs at the Table", "swap", 190, "One guest buys the oil, one sells the arms, one lives next door. Seat them well apart.").any(&["sau_look_east", "sau_gulf_calm"]).not(&["sau_one_patron"]).needs(&[C::Year(2020)])
            .gives(&[R::Toward("CHN", 7), R::Toward("IRN", 7), R::Toward("USA", -4), R::Heat(F::Gulf, -10), R::Gain(E::InfluenceGain, 4)]),
        focus("sau_one_patron", WOR, "One Old Friend, in Writing", "scroll", 180, "Seventy years on a handshake. Get it signed.").any(&["sau_american_roof", "sau_quiet_friend"]).not(&["sau_balance"]).needs(&[C::Year(2020)])
            .gives(&[R::Offer("USA", Pact::Alliance), R::Toward("USA", 8), R::Toward("IRN", -6), R::Toward("CHN", -4)]),
        focus("sau_vision_due", STA, "The Year on the Poster", "calendar", 210, "The poster promised a year. It is nearly here, and people have kept the poster.").any(&["sau_balance", "sau_one_patron", "sau_rock_tombs"]).needs(&[C::Year(2023), C::Finished(24)])
            .gives(&[R::Factory(Good::Services), R::Tech("green_hydrogen"), R::Legitimacy(6), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("sau_hosts", "Hosts of the World", "handshake", "Every language on earth asks where the buses are.", &[(E::EnvoyEffect, 7), (E::Income, 6)], End::Years(15)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const IRN: FocusLate = FocusLate {
    focuses: &[
        focus("irn_wells", ECO, "The Falling Wells", "drop", 190, "The well is three hundred metres deep. Grandfather's was thirty.").any(&["irn_lake", "irn_villages"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("drip_irrigation"), R::Group(G::Farmers, 6), R::Gain(E::FoodCapacity, 3), R::Gain(E::Cash, -25)]),
        focus("irn_young_firms", ECO, "The Garage in Tehran", "lightbulb", 170, "Every blocked website has a local twin with better jokes.").any(&["irn_knowledge", "irn_foreign_money"]).not(&["irn_foundations"]).needs(&[C::Year(2014)])
            .gives(&[R::Spirit("irn_twins"), R::Group(G::Professionals, 8), R::Group(G::Security, -4)]),
        focus("irn_foundations", ECO, "The Holy Balance Sheet", "vault", 160, "The charity owns a bank, a shipping line and four hundred hotels. It does not publish accounts.").any(&["irn_refineries", "irn_guards_state"]).not(&["irn_young_firms"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 45), R::Loyalty(8), R::Group(G::Business, -8), R::Legitimacy(-5)]),
        focus("irn_loosen_scarf", SOC, "Her Own Decision", "t_shirt", 180, "A strip of cloth, a van on the corner, and half a century of argument. End it.").any(&["irn_women", "irn_cinema"]).not(&["irn_cameras"]).needs(&[C::Year(2016)])
            .gives(&[R::Unrest(-10), R::Gain(E::Approval, 8), R::Group(G::Faith, -10), R::Loyalty(-6), R::Letter("irn_sermon", 60)]),
        focus("irn_cameras", SOC, "Cameras at the Crossing", "eye", 150, "The fine arrives by text message, with a photograph.").all(&["irn_patrols"]).open(&[C::Unelected]).not(&["irn_loosen_scarf"]).needs(&[C::Year(2016)])
            .gives(&[R::Service(B::CounterIntelligence, 1), R::Group(G::Faith, 6), R::Unrest(10), R::Legitimacy(-8), R::Gain(E::Approval, -7)]).lean(-6),
        focus("irn_gulf_bridge", WOR, "Coffee Across the Water", "chats", 180, "Two foreign ministers, one small pot, no photographs until the second cup.").all(&["irn_riyadh"]).needs(&[C::Year(2018)])
            .gives(&[R::Offer("SAU", Pact::Trade), R::Heat(F::Gulf, -12), R::Toward("SAU", 8), R::Region("middle_east", 3)]),
        focus("irn_scholars_home", SOC, "Come Home, Doctor", "graduation", 190, "The best surgeons in California cook their grandmothers' stew. Ask them back.").any(&["irn_young_firms", "irn_loosen_scarf"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::Research, 5), R::Tech("targeted_therapies"), R::Group(G::Professionals, 6)]),
        focus("irn_new_settlement", STA, "A Settlement Between Generations", "scales", 210, "Those who made the revolution and those who were born into the queue. One table, one night, no cameras.").any(&["irn_loosen_scarf", "irn_foundations", "irn_scholars_home"]).needs(&[C::Year(2022), C::UnrestBelow(45), C::Finished(20)])
            .gives(&[R::Legitimacy(10), R::Unrest(-10), R::Gain(E::Prestige, 4), R::Succession(8)]),
    ],
    spirits: &[
        spirit("irn_twins", "Local Twins", "device_mobile", "The taxi app knows a short cut through the bazaar.", &[(E::Income, 7), (E::Research, 3)], End::Years(12)),
    ],
    letters: &[
        letter("irn_sermon", "The Sermon at the Shrine", "A senior cleric will speak on Friday. The text is said to be long, and to mention you.", &[
            ("Visit him first and drink his tea", &[R::Group(G::Faith, 6), R::Gain(E::Approval, -2)]),
            ("Let him speak", &[R::Group(G::Civic, 5), R::Loyalty(-4), R::Unrest(3)]),
        ]),
    ],
};
#[rustfmt::skip]
pub(super) const CUB: FocusLate = FocusLate {
    focuses: &[
        focus("cub_sun_roof", ECO, "Sun on Every Roof", "leaf", 180, "The one import that arrives daily, free, at six in the morning.").all(&["cub_energy_revolution"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Approval, 3)]),
        focus("cub_small_firms", ECO, "Up to a Hundred Workers", "storefront", 170, "The baker may hire a baker. The word 'boss' is avoided.").any(&["cub_own_account", "cub_one_currency"]).not(&["cub_state_plan"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::GuidedMarket), R::Group(G::Business, 8), R::Gain(E::Income, 8), R::Wing(Wing::OldGuard, -4)]),
        focus("cub_state_plan", ECO, "The Plan, Revised", "list", 150, "Ninth edition. The introduction thanks the readers of the eighth.").any(&["cub_battle", "cub_barracks_business"]).not(&["cub_small_firms"]).needs(&[C::Year(2016)])
            .gives(&[R::Law(S::CommandEconomy), R::Loyalty(7), R::Group(G::Labour, 4), R::Gain(E::Income, -4)]),
        focus("cub_family_code", SOC, "Every Kind of Family", "heart", 160, "Four hundred paragraphs and six million opinions. It passes, with dancing.").any(&["cub_music", "cub_faith"]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::FamilyCare), R::Group(G::Civic, 7), R::Group(G::Faith, -4), R::World(2)]),
        focus("cub_open_line", SOC, "Signal in the Park", "wifi_high", 160, "One bench, forty telephones, and a cousin crying happily in Tampa.").any(&["cub_school_seas", "cub_word_free"]).needs(&[C::Year(2013)])
            .gives(&[R::Tech("broadband_networks"), R::Group(G::Professionals, 6), R::Unrest(3), R::Spirit("cub_connected")]),
        focus("cub_north", WOR, "Ninety Miles of Water", "sailboat", 180, "A ferry, twice a day. It is all anybody ever wanted.").any(&["cub_thaw", "cub_open_harbour"]).not(&["cub_far_friends"]).needs(&[C::Year(2018)])
            .gives(&[R::Offer("USA", Pact::Trade), R::Toward("USA", 10), R::Group(G::Business, 5), R::Wing(Wing::OldGuard, -3)]),
        focus("cub_far_friends", WOR, "Friends with Long Arms", "anchor", 170, "A listening post for one, a harbour for the other, buses from both.").any(&["cub_old_friend_east", "cub_red_tide"]).not(&["cub_north"]).needs(&[C::Year(2018)])
            .gives(&[R::Treaty("CHN", D::Trade, D::Investment), R::Toward("RUS", 7), R::Toward("USA", -8), R::Gain(E::Cash, 30)]),
        focus("cub_last_beard", STA, "The Grandchildren's Island", "users", 210, "The last of the old commanders hands over his keys. One of them fits nothing.").any(&["cub_north", "cub_far_friends"]).needs(&[C::Year(2022), C::Finished(22)])
            .gives(&[R::Succession(12), R::Legitimacy(7), R::Gain(E::Approval, 5), R::Unrest(-5)]),
    ],
    spirits: &[
        spirit("cub_connected", "The Island Is Online", "wifi_high", "Everyone has seen the same video by Tuesday.", &[(E::Income, 6), (E::Research, 2), (E::Covert, -3)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const PRK: FocusLate = FocusLate {
    focuses: &[
        focus("prk_telephones", SOC, "Six Million Telephones", "device_mobile", 170, "It calls anyone in the country. It also photographs what you were looking at.").any(&["prk_technocrats", "prk_whistle"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("packet_networks"), R::Service(B::CounterIntelligence, 1), R::Gain(E::Approval, 3), R::Unrest(2)]),
        focus("prk_money_masters", ECO, "The Masters of Money", "hand_coins", 170, "On paper it is a state restaurant. The state would like to know whose.").any(&["prk_open_kitchens", "prk_field_house"]).not(&["prk_squeeze"]).needs(&[C::Year(2014)])
            .gives(&[R::Spirit("prk_donju"), R::Group(G::Business, 9), R::Loyalty(-5)]),
        focus("prk_squeeze", ECO, "The State Takes the Till", "vault", 150, "The market stays. The profit moves to another building.").any(&["prk_closed_door", "prk_juche_steel"]).not(&["prk_money_masters"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 25), R::Loyalty(7), R::Group(G::Business, -9), R::Unrest(6)]),
        focus("prk_skyline", SOC, "Pink Towers", "buildings", 190, "Fifty storeys. Get to know the people on the third.").any(&["prk_juche_steel", "prk_money_masters"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Approval, 4), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -25), R::Group(G::Security, 3)]),
        focus("prk_clinics", SOC, "Medicine in the Provinces", "first_aid", 180, "The doctor has a stethoscope, a garden and no aspirin.").any(&["prk_grandmothers", "prk_3"]).needs(&[C::Year(2018)])
            .gives(&[R::Tech("universal_vaccination"), R::Gain(E::Approval, 6), R::Unrest(-5), R::World(2)]),
        focus("prk_open_sea", WOR, "Fishing Boats with Permission", "boat", 180, "Three navies agree to look the other way, at the squid.").any(&["prk_peace_treaty", "prk_singapore"]).not(&["prk_locked_bay"]).needs(&[C::Year(2019)])
            .gives(&[R::Heat(F::Korea, -14), R::Talks(F::Korea, 10), R::Foothold("KOR", 5), R::Group(G::Security, -5)]),
        focus("prk_locked_bay", WOR, "A Locked Bay", "lock", 160, "No one in, no one out, not even the seagulls without papers.").any(&["prk_brink", "prk_mountain_fort"]).not(&["prk_open_sea"]).needs(&[C::Year(2019)])
            .gives(&[R::Heat(F::Korea, 8), R::Loyalty(8), R::Gain(E::FoodCapacity, -3), R::World(-3)]).lean(-3),
        focus("prk_ordinary", STA, "An Ordinary Country", "house", 210, "Visas, football results, a complaint about the trains. It sounds dull. It would be a miracle.").any(&["prk_open_sea", "prk_clinics"]).needs(&[C::Year(2022), C::InfamyBelow(45), C::Finished(20)])
            .gives(&[R::Law(S::OpenRecords), R::World(7), R::Legitimacy(8), R::Loyalty(-6), R::Gain(E::Approval, 6)]),
    ],
    spirits: &[
        spirit("prk_donju", "The Masters of Money", "coins", "She sells coal, bus tickets and, for a friend, an apartment.", &[(E::Income, 9), (E::PublicMood, 1), (E::Covert, -4)], End::Years(12)),
    ],
    letters: &[],
};
#[rustfmt::skip]
pub(super) const MMR: FocusLate = FocusLate {
    focuses: &[
        focus("mmr_sim_card", SOC, "The Two-Dollar Telephone Card", "device_mobile", 160, "Last year it cost a house. Today there is a queue of monks.").any(&["mmr_schools", "mmr_open_market"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("broadband_networks"), R::Gain(E::Approval, 5), R::Group(G::Professionals, 5), R::Letter("mmr_rumour", 200)]),
        focus("mmr_jade", ECO, "The Mountain of Jade", "hexagon", 180, "Half the value of the hill leaves at night. Put a weighbridge on the road.").any(&["mmr_cronies", "mmr_forest"]).not(&["mmr_jade_generals"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Income, 11), R::Legitimacy(5), R::Group(G::Security, -7), R::Group(G::Civic, 4)]),
        focus("mmr_jade_generals", ECO, "The Generals' Share", "medal", 130, "The weighbridge is broken. It has been broken by a professional.").any(&["mmr_cronies", "mmr_iron"]).not(&["mmr_jade"]).needs(&[C::Year(2014)])
            .gives(&[R::Gain(E::Cash, 35), R::Group(G::Security, 8), R::Legitimacy(-7), R::Unrest(5)]),
        focus("mmr_delta_rice", ECO, "Rice Bowl Again", "grains", 180, "Before the war this delta fed half the continent. The canals remember.").any(&["mmr_3", "mmr_storm"]).needs(&[C::Year(2015)])
            .gives(&[R::Factory(Good::Grain), R::Group(G::Farmers, 8), R::Region("south_asia", 3)]),
        focus("mmr_temples", ECO, "Two Thousand Temples at Dawn", "map_trifold", 170, "Balloons rise, cameras click, and a cow walks through every photograph.").any(&["mmr_garments", "mmr_open_market"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Income, 7), R::World(2), R::Group(G::Faith, 4)]),
        focus("mmr_return", SOC, "Return of the Refugees", "path", 190, "Members of the Muslim minority who fled to Bangladesh in the early 1990s still live in camps there. Negotiate a safe return.").any(&["mmr_all_peoples", "mmr_federal"]).not(&["mmr_silence"]).needs(&[C::Year(2018)])
            .gives(&[R::Foothold("BGD", 10), R::Infamy(-12), R::World(6), R::Group(G::Faith, -6), R::Party(-8)]),
        focus("mmr_young_army", ARM, "Soldiers Who Answer to Parliament", "shield_star", 200, "The budget is read aloud, line by line, for the first time. It takes until evening.").any(&["mmr_first_parliament", "mmr_federal"]).open(&[C::Elected]).needs(&[C::Year(2018)])
            .gives(&[R::Law(S::VolunteerArmy), R::Legitimacy(9), R::Group(G::Security, -8), R::Group(G::Civic, 7)]),
        focus("mmr_eight_stars", STA, "A Flag with Room on It", "flag", 210, "Every people gets a star. Then someone finds another people.").any(&["mmr_return", "mmr_young_army", "mmr_delta_rice"]).needs(&[C::Year(2022), C::UnrestBelow(45), C::Finished(20)])
            .gives(&[R::Spirit("mmr_room"), R::Unrest(-9), R::Legitimacy(7), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("mmr_room", "Room for Everyone", "users_four", "The school sings the anthem in the valley's own language, slightly flat.", &[(E::PublicMood, 2), (E::Income, 6)], End::Years(20)),
    ],
    letters: &[
        letter("mmr_rumour", "It Was on the Telephone", "A false story about a tea shop has travelled through three townships in an hour. In the fourth, men are gathering.", &[
            ("Send monks and teachers from house to house", &[R::Unrest(-3), R::Group(G::Civic, 5), R::Gain(E::Cash, -8)]),
            ("Switch the network off", &[R::Unrest(4), R::Group(G::Professionals, -6), R::Group(G::Security, 4)]),
        ]),
    ],
};
