//! North Korea. Background: a personal dictatorship in a party state, just past a deadly
//! famine, with a very large army, no peace treaty since 1953, broken industry, coal and
//! metals in the hills, and a careful opening from the South. Weapons programmes are left
//! to other systems. Hard paths here cost lives and standing, and the texts say so.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "PRK",
    motto: "Isolation, scarcity and total control",
    limbs: ["Industry and Farming", "Famine and Society", "The Leadership", "Korea and the World", "The Armed Forces"],
    trunk: [
        local("Industrial Restart", "Direct scarce fuel and parts to factories that can resume production.", &[]),
        local("Local Hydropower", "Mobilise local labour to build small dams and power stations.", &[]),
        local("Potato Expansion", "Plant potatoes on upland farms where rice yields are poor.", &[]),
        local("Coal and Seafood Exports", "Expand exports that bring in foreign currency.", &[R::Factory(Good::Coal)]),
        local("On-the-Spot Guidance", "Publicise the leader's inspections and issue direct instructions to local officials.", &[]),
        local("Accurate Harvest Reports", "Require ministries to report actual production instead of planned totals.", &[]),
        local("Food Distribution", "Restore regular grain rations through the public distribution system.", &[]),
        local("New Diplomatic Relations", "Open relations with European and Asia-Pacific countries.", &[]),
        local("Controlled Foreign Visits", "Invite selected foreign guests on closely supervised visits.", &[]),
        local("Foreign Reconnaissance", "Improve intelligence collection on South Korea, Japan and the United States.", &[]),
        local("Army Labour Review", "Balance military training with the use of soldiers in farming and construction.", &[]),
        local("Forward Artillery", "Strengthen tunnels and artillery positions near the inter-Korean border.", &[]),
    ],
    late: super::late::PRK,
    own: &[
        focus("prk_3", SOC, "Famine Recovery", "grains", 150, "Put food production and distribution ahead of other state programmes.").all(&["social_contract"])
            .gives(&[R::EndSpirit("prk_famine"), R::Gain(E::FoodCapacity, 5), R::Gain(E::Approval, 5), R::Unrest(-5)]).lean(18),
        focus("prk_open_kitchens", SOC, "International Food Aid", "hand_heart", 110, "Admit aid workers and allow visits outside the capital.").all(&["prk_3"]).not(&["prk_closed_door"])
            .gives(&[R::World(5), R::Tech("universal_vaccination"), R::Gain(E::PublicMood, 1), R::Loyalty(-4), R::Infamy(-6)]),
        focus("prk_closed_door", SOC, "Restricted Aid Access", "eye_slash", 80, "Expel foreign monitors to protect secrecy, leaving more people without care.").all(&["prk_3"]).not(&["prk_open_kitchens"])
            .gives(&[R::Law(S::ClosedBorders), R::Gain(E::Covert, 10), R::Gain(E::Approval, -4), R::World(-3), R::Loyalty(5)]),
        focus("prk_grandmothers", SOC, "Local Markets", "storefront", 130, "Tolerate household trade that supplements failing state rations.").any(&["prk_open_kitchens", "prk_closed_door"]).not(&["prk_whistle"])
            .gives(&[R::Spirit("prk_markets"), R::Law(S::GuidedMarket), R::Loyalty(-4), R::Gain(E::Approval, 5)]).lean(5),
        focus("prk_whistle", SOC, "Market Crackdown", "megaphone", 90, "Replace the currency and limit private trade, wiping out household savings.").any(&["prk_open_kitchens", "prk_closed_door"]).not(&["prk_grandmothers"])
            .gives(&[R::Law(S::CommandEconomy), R::Unrest(8), R::Gain(E::Approval, -7), R::Wing(Wing::OldGuard, 6), R::Letter("prk_apology", 60)]),
        focus("prk_smuggled_drama", SOC, "Foreign Media Smuggling", "television", 160, "Ease punishment for sharing South Korean films and broadcasts.").any(&["prk_grandmothers", "prk_whistle"]).needs(&[C::Finished(10)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Loyalty(-5), R::Foothold("KOR", 6), R::Group(G::Professionals, 5)]),
        focus("prk_camps", SOC, "Closure of the Prison Camps", "key", 170, "Release political prisoners, admit past abuses and close the camp system.").any(&["prk_open_kitchens", "prk_after"]).needs(&[C::Any(&[C::Elected, C::UnrestAbove(35)])])
            .gives(&[R::World(9), R::Infamy(-14), R::Legitimacy(8), R::Loyalty(-10), R::Gain(E::Prestige, 5)]).lean(-14),
        focus("prk_zone", ECO, "Inter-Korean Industrial Zone", "factory", 150, "Open a joint zone for South Korean factories under strict supervision.").all(&["growth_compact"]).not(&["prk_juche_steel"])
            .gives(&[R::Spirit("prk_joint_zone"), R::Factory(Good::Consumer), R::Foothold("KOR", 8), R::Heat(F::Korea, -8)]).lean(5),
        focus("prk_juche_steel", ECO, "Self-Reliant Steel", "hammer", 140, "Produce steel with domestic coal, despite high costs.").all(&["growth_compact"]).not(&["prk_zone"])
            .gives(&[R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Law(S::SelfReliance), R::Loyalty(5)]).lean(5),
        focus("prk_mines", ECO, "Mineral Development", "mountains", 150, "Expand mines and sell zinc and magnesite through agreements with China.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Metals), R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Income, 6)]),
        focus("prk_field_house", ECO, "Family Farming Plots", "plant", 140, "Let farm families keep part of the harvest to encourage production.").any(&["prk_grandmothers", "prk_zone"])
            .gives(&[R::Gain(E::FoodCapacity, 6), R::Group(G::Farmers, 10), R::Wing(Wing::Reform, 7)]),
        focus("prk_electric_night", ECO, "Power Station Repairs", "lightning", 170, "Repair the grid and build new capacity to reduce blackouts.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Tech("combined_cycle"), R::Gain(E::PublicMood, 1)]),
        focus("prk_special_provinces", ECO, "Special Economic Zones", "map", 200, "Offer foreign companies tax relief in selected coastal and border areas.").any(&["prk_zone", "prk_field_house"]).needs(&[C::Finished(16)])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Services), R::Offer("CHN", Pact::Trade), R::Offer("RUS", Pact::Trade)]),
        focus("prk_portraits", STA, "Leadership Cult", "crown", 90, "Increase loyalty education, surveillance and compulsory public ceremonies.").all(&["open_government"]).open(&[C::Unelected]).not(&["prk_technocrats"])
            .gives(&[R::Loyalty(10), R::Wing(Wing::OldGuard, 7), R::Service(B::CounterIntelligence, 8), R::Group(G::Professionals, -5)]),
        focus("prk_technocrats", STA, "Technocratic Cabinet", "chats", 130, "Give professional ministers more responsibility for economic policy.").all(&["open_government"]).open(&[C::Unelected]).not(&["prk_portraits"])
            .gives(&[R::Gain(E::Administration, 6), R::Wing(Wing::Reform, 8), R::Loyalty(-4), R::Group(G::CivilService, 6)]),
        focus("prk_heir", STA, "Hereditary Succession", "user", 150, "Prepare the leader's son for power through public titles and military posts.").any(&["prk_portraits", "prk_technocrats"]).open(&[C::Rule(&[Regime::Personalist])]).not(&["prk_collective"])
            .gives(&[R::Succession(28), R::Loyalty(4), R::Letter("prk_uncle", 1000)]).lean(8),
        focus("prk_collective", STA, "Return to Party Rule", "users_four", 160, "Hold a Party congress and restore collective institutions.").any(&["prk_technocrats"]).open(&[C::Rule(&[Regime::Personalist])]).not(&["prk_heir"])
            .gives(&[R::Law(S::OnePartyRule), R::Succession(12), R::Loyalty(-6)]).lean(-6),
        focus("prk_generals", STA, "Military Council", "medal", 90, "Form a ruling committee of senior officers with quiet support from Beijing.").open(&[C::Rule(&[Regime::Military, Regime::SingleParty])])
            .gives(&[R::Loyalty(9), R::Gain(E::Administration, 4), R::Toward("CHN", 6), R::Unrest(-4)]),
        focus("prk_after", STA, "Democratic Transition", "door_open", 110, "End compulsory propaganda, permit free media and disband the political police.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Law(S::CommunityPolicing), R::World(10), R::Legitimacy(12), R::Spirit("prk_morning")]).lean(20),
        focus("prk_2", WOR, "Sunshine Policy Response", "handshake", 130, "Accept talks, aid and reunions between families divided by the Korean War.").all(&["foreign_service"]).not(&["prk_brink"])
            .gives(&[R::Talks(F::Korea, 16), R::Heat(F::Korea, -14), R::Foothold("KOR", 10), R::Gain(E::Cash, 20)]).lean(5),
        focus("prk_brink", WOR, "Brinkmanship", "warning", 110, "Use military threats to extract concessions, at the cost of wider isolation.").all(&["foreign_service"]).not(&["prk_2"])
            .gives(&[R::Heat(F::Korea, 16), R::Gain(E::Tension, 3), R::Gain(E::Cash, 30), R::Infamy(6), R::Toward("JPN", -8), R::Toward("USA", -6)]).lean(3),
        focus("prk_lips_teeth", WOR, "Alliance with China", "handshake", 110, "Seek more fuel, technology and political support from Beijing.").all(&["foreign_service"])
            .gives(&[R::Treaty("CHN", D::Research, D::Energy), R::Toward("CHN", 8), R::Gain(E::EnergyCapacity, 3)]).lean(8),
        focus("prk_abducted", WOR, "Return of Abductees", "envelope", 130, "Admit the abduction of Japanese citizens and return survivors to their families.").any(&["prk_2", "summit_circuit"])
            .gives(&[R::Toward("JPN", 16), R::Infamy(-6), R::Group(G::Security, -6), R::Embassy("JPN")]),
        focus("prk_singapore", WOR, "Summit with Washington", "chats", 170, "Hold direct leader-level talks with the United States on security and relations.").any(&["prk_2", "prk_brink"]).needs(&[C::Friend("USA", -50)])
            .gives(&[R::Toward("USA", 22), R::Talks(F::Korea, 18), R::Gain(E::Prestige, 8), R::Embassy("USA")]),
        mission("prk_peace_treaty", WOR, "Korean Peace Settlement", "dove", "See the Korean dispute cool below twenty-five, or settled.").any(&["prk_2", "prk_singapore"])
            .needs(&[C::Quiet(F::Korea, 25)]).gives(&[R::Gain(E::Procurement, 12), R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 10)]),
        mission("prk_no_embargo", WOR, "End of Sanctions", "boat", "Live without sanctions from any power.").any(&["prk_singapore", "prk_abducted"])
            .needs(&[C::NoSanctions]).gives(&[R::Gain(E::Income, 12), R::Factory(Good::Consumer), R::Gain(E::Approval, 5)]),
        focus("prk_railway", WOR, "Inter-Korean Railway", "train", 190, "Reconnect railways across the demilitarised zone and open transit to Russia.").all(&["prk_2"]).needs(&[C::Friend("KOR", -30)])
            .gives(&[R::Offer("RUS", Pact::Trade), R::Foothold("KOR", 10), R::Tech("trunk_routes"), R::Gain(E::Income, 8)]),
        focus("prk_1", ARM, "Military First Policy", "shield", 130, "Give the armed forces priority in food, fuel and funding, at civilian expense.").all(&["force_review"]).not(&["prk_swords"])
            .gives(&[R::Gain(E::Army, 9), R::Gain(E::Readiness, 12), R::Group(G::Security, 8), R::Gain(E::PublicMood, -1), R::Spirit("prk_army_first")]).lean(8),
        focus("prk_swords", ARM, "Army Builders", "wrench", 130, "Move surplus soldiers from combat units to housing and infrastructure work.").all(&["force_review"]).not(&["prk_1"])
            .gives(&[R::Gain(E::Army, -8), R::Gain(E::Procurement, 10), R::Gain(E::Production, 2), R::Group(G::Security, -7), R::Heat(F::Korea, -6)]),
        focus("prk_catalogue", ARM, "Covert Arms Sales", "package", 130, "Sell weapons abroad through concealed shipping networks.").any(&["prk_1", "prk_brink"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Income, 7), R::Toward("IRN", 8), R::Infamy(5)]),
        focus("prk_keyboard", ARM, "Cyber Operations Unit", "device_mobile", 180, "Train units for espionage, disruption and theft through foreign networks.").all(&["listening_posts"]).needs(&[C::Finished(11)])
            .gives(&[R::Tech("offensive_cyber"), R::Service(B::CovertAction, 14), R::Gain(E::Income, 6), R::Infamy(4)]),
        focus("prk_mountain_fort", ARM, "Fortress Defence", "castle_turret", 160, "Expand tunnels, reserves and protected positions across the country.").any(&["prk_1", "joint_command"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Combat, 4), R::Commander]),
        focus("prk_satellite", ARM, "Satellite Launch", "rocket_launch", 200, "Launch a satellite to gain prestige, alarming Japan and neighbouring states.").any(&["prk_mountain_fort", "prk_keyboard", "prk_swords"]).needs(&[C::Finished(15)])
            .gives(&[R::Tech("satellite_imaging"), R::Gain(E::Prestige, 7), R::Toward("JPN", -6), R::Heat(F::Korea, 5)]),
    ],
    spirits: &[
        spirit("prk_famine", "Famine", "grains", "Food shortages and disease continue after years of crop failure and economic collapse.", &[(E::PublicMood, -1), (E::Production, -2)], End::Open).opening(),
        spirit("prk_markets", "Growth of Markets", "storefront", "Household trade improves supplies and reduces dependence on the state.", &[(E::Income, 12), (E::PublicMood, 1), (E::Covert, -5)], End::Years(15)),
        spirit("prk_joint_zone", "Joint Industrial Zone", "factory", "South Korean factories provide jobs and foreign income.", &[(E::Income, 14)], End::While(C::Quiet(F::Korea, 65))),
        spirit("prk_army_first", "Military Priority", "medal", "Defence takes resources needed by civilian industry.", &[(E::Combat, 4), (E::Income, -8)], End::Rule),
        spirit("prk_morning", "Democratic Transition", "door_open", "People can speak and organise without fear of political prison.", &[(E::PublicMood, 3), (E::EnvoyEffect, 10)], End::While(C::Elected)),
    ],
    letters: &[
        letter("prk_apology", "Currency Reform Protests", "The new currency has destroyed household savings, and crowds have attacked officials.", &[
            ("Apologise and pay compensation", &[R::Unrest(-8), R::Gain(E::Cash, -20), R::Loyalty(-4), R::Gain(E::Approval, 4)]),
            ("Blame the finance minister", &[R::Unrest(4), R::Loyalty(5), R::Infamy(3)]),
        ]),
        letter("prk_uncle", "Rival in the Ruling Family", "A powerful relative is accused of building a rival network around the heir.", &[
            ("Remove him from office", &[R::Loyalty(-3), R::Succession(5)]),
            ("Arrest and execute him", &[R::Loyalty(8), R::Succession(10), R::Toward("CHN", -10), R::Infamy(5)]),
        ]),
    ],
};
