//! North Korea. Background: a personal dictatorship in a party state, just past a deadly
//! famine, with a very large army, no peace treaty since 1953, broken industry, coal and
//! metals in the hills, and a careful opening from the South. Weapons programmes are left
//! to other systems. Hard paths here cost lives and standing, and the texts say so.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "PRK",
    motto: "One song, no questions",
    limbs: ["Mines and Plots", "The Hungry Years", "The Centre", "The Line and Beyond", "The Army First"],
    trunk: [
        local("The Second Hard March", "The factories stand still so long that birds nest in them.", &[]),
        local("Small Dams Everywhere", "Schoolchildren carry the stones. The bulbs glow, faintly.", &[]),
        local("The Potato Revolution", "It grows on slopes, in frost and in speeches.", &[]),
        local("Seafood, Statues, Coal", "Sculptors on contract to presidents who like to be tall.", &[R::Factory(Good::Coal)]),
        local("On-the-Spot Guidance", "Men with notebooks follow a man without one.", &[]),
        local("A List That Is True", "One ministry reports the real harvest. The clerk packs a bag, just in case.", &[]),
        local("The Morning Distribution", "Rice, three hundred grams. On good days it is rice.", &[]),
        local("Eleven New Flagpoles", "Italy, Australia, Britain: the world is curious.", &[]),
        local("Guests from Far Away", "The streets are swept, the shops are filled for an afternoon.", &[]),
        local("The Reconnaissance Bureau", "They read the enemy's newspapers. Nobody else may.", &[]),
        local("A Million Uniforms", "Half of them are planting rice today.", &[]),
        local("Tunnels and Guns", "Ten thousand barrels point at one city. That city has the better cinema.", &[]),
    ],
    late: super::late::PRK,
    own: &[
        focus("prk_3", SOC, "Arduous Harvest", "grains", 150, "First of all, eat. Every other plan starts after breakfast.").all(&["social_contract"])
            .gives(&[R::EndSpirit("prk_famine"), R::Gain(E::FoodCapacity, 5), R::Gain(E::Approval, 5), R::Unrest(-5)]).lean(18),
        focus("prk_open_kitchens", SOC, "Let the Aid Workers In", "hand_heart", 110, "They ask to see the villages. That is the condition, and the danger.").all(&["prk_3"]).not(&["prk_closed_door"])
            .gives(&[R::World(5), R::Tech("universal_vaccination"), R::Gain(E::PublicMood, 1), R::Loyalty(-4), R::Infamy(-6)]),
        focus("prk_closed_door", SOC, "No Foreign Eyes", "eye_slash", 80, "The clinics empty again, and nobody will be counting.").all(&["prk_3"]).not(&["prk_open_kitchens"])
            .gives(&[R::Law(S::ClosedBorders), R::Gain(E::Covert, 10), R::Gain(E::Approval, -4), R::World(-3), R::Loyalty(5)]),
        focus("prk_grandmothers", SOC, "The Frog Market", "storefront", 130, "Grandmothers sell batteries by the road and hop away when the inspectors come.").any(&["prk_open_kitchens", "prk_closed_door"]).not(&["prk_whistle"])
            .gives(&[R::Spirit("prk_markets"), R::Law(S::GuidedMarket), R::Loyalty(-4), R::Gain(E::Approval, 5)]).lean(5),
        focus("prk_whistle", SOC, "Blow the Whistle on the Markets", "megaphone", 90, "New banknotes overnight. The savings of a generation become kindling.").any(&["prk_open_kitchens", "prk_closed_door"]).not(&["prk_grandmothers"])
            .gives(&[R::Law(S::CommandEconomy), R::Unrest(8), R::Gain(E::Approval, -7), R::Wing(Wing::OldGuard, 6), R::Letter("prk_apology", 60)]),
        focus("prk_smuggled_drama", SOC, "Dramas on a Memory Stick", "television", 160, "Everybody knows how the series ends. Nobody admits it.").any(&["prk_grandmothers", "prk_whistle"]).needs(&[C::Year(2008)])
            .gives(&[R::Gain(E::PublicMood, 1), R::Loyalty(-5), R::Foothold("KOR", 6), R::Group(G::Professionals, 5)]),
        focus("prk_camps", SOC, "Open the Gates in the Mountains", "key", 170, "The camps are on no map. People walk out who had stopped counting years.").any(&["prk_open_kitchens", "prk_after"]).needs(&[C::Any(&[C::Elected, C::Year(2006)])])
            .gives(&[R::World(9), R::Infamy(-14), R::Legitimacy(8), R::Loyalty(-10), R::Gain(E::Prestige, 5)]).lean(-14),
        focus("prk_zone", ECO, "The Zone Behind the Fence", "factory", 150, "Southern machines, northern hands, one gate and four hundred cameras.").all(&["growth_compact"]).not(&["prk_juche_steel"])
            .gives(&[R::Spirit("prk_joint_zone"), R::Factory(Good::Consumer), R::Foothold("KOR", 8), R::Heat(F::Korea, -8)]).lean(5),
        focus("prk_juche_steel", ECO, "Steel from Our Own Coal", "hammer", 140, "It costs three times as much and is entirely ours.").all(&["growth_compact"]).not(&["prk_zone"])
            .gives(&[R::Factory(Good::Steel), R::Factory(Good::Machinery), R::Law(S::SelfReliance), R::Loyalty(5)]).lean(5),
        focus("prk_mines", ECO, "What the Mountain Holds", "mountains", 150, "Magnesite, zinc, and a buyer across the river who drives a hard bargain.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Metals), R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Income, 6)]),
        focus("prk_field_house", ECO, "Leave a Third to the Family", "plant", 140, "The collective field is flat. The private strip is up to your knees.").any(&["prk_grandmothers", "prk_zone"])
            .gives(&[R::Gain(E::FoodCapacity, 6), R::Group(G::Farmers, 10), R::Wing(Wing::Reform, 7)]),
        focus("prk_electric_night", ECO, "Light Seen from Space", "lightning", 170, "On the photograph there is one dot. Make it two.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 7), R::Tech("combined_cycle"), R::Gain(E::PublicMood, 1)]),
        focus("prk_special_provinces", ECO, "Twenty-Two Special Zones", "map", 200, "Beaches, ski slopes, tax holidays. One tourist, so far.").any(&["prk_zone", "prk_field_house"]).needs(&[C::Year(2013)])
            .gives(&[R::Factory(Good::Consumer), R::Factory(Good::Services), R::Offer("CHN", Pact::Trade), R::Offer("RUS", Pact::Trade)]),
        focus("prk_portraits", STA, "The Portraits Are Dusted", "crown", 90, "There is a special cloth, and an inspection of the cloth.").all(&["open_government"]).open(&[C::Unelected]).not(&["prk_technocrats"])
            .gives(&[R::Loyalty(10), R::Wing(Wing::OldGuard, 7), R::Service(B::CounterIntelligence, 8), R::Group(G::Professionals, -5)]),
        focus("prk_technocrats", STA, "A Cabinet That May Speak", "chats", 130, "A minister says a number out loud. He keeps his post.").all(&["open_government"]).open(&[C::Unelected]).not(&["prk_portraits"])
            .gives(&[R::Gain(E::Administration, 6), R::Wing(Wing::Reform, 8), R::Loyalty(-4), R::Group(G::CivilService, 6)]),
        focus("prk_heir", STA, "A New Portrait", "user", 150, "A plump young man appears in a photograph, in the second row, without a name.").any(&["prk_portraits", "prk_technocrats"]).open(&[C::Rule(&[Regime::Personalist])]).not(&["prk_collective"])
            .gives(&[R::Succession(28), R::Loyalty(4), R::Letter("prk_uncle", 1000)]).lean(8),
        focus("prk_collective", STA, "The Party Remembers It Is a Party", "users_four", 160, "A congress meets. The last one was twenty years ago.").any(&["prk_technocrats"]).open(&[C::Rule(&[Regime::Personalist])]).not(&["prk_heir"])
            .gives(&[R::Law(S::OnePartyRule), R::Succession(12), R::Loyalty(-6)]).lean(-6),
        focus("prk_generals", STA, "The Marshals' Committee", "medal", 90, "The limousine has a different passenger. The song is the same, one verse shorter.").open(&[C::Rule(&[Regime::Military, Regime::SingleParty])])
            .gives(&[R::Loyalty(9), R::Gain(E::Administration, 4), R::Toward("CHN", 6), R::Unrest(-4)]),
        focus("prk_after", STA, "The First Free Morning", "door_open", 110, "Someone turns off the loudspeaker. The silence is enormous.").open(&[C::Elected])
            .gives(&[R::Law(S::FreePress), R::Law(S::CommunityPolicing), R::World(10), R::Legitimacy(12), R::Spirit("prk_morning")]).lean(20),
        focus("prk_2", WOR, "Sunshine Channel", "handshake", 130, "Grandparents meet for two hours after fifty years. They bring photographs and socks.").all(&["foreign_service"]).not(&["prk_brink"])
            .gives(&[R::Talks(F::Korea, 16), R::Heat(F::Korea, -14), R::Foothold("KOR", 10), R::Gain(E::Cash, 20)]).lean(5),
        focus("prk_brink", WOR, "The Art of the Brink", "warning", 110, "Walk to the edge, look down, send an invoice.").all(&["foreign_service"]).not(&["prk_2"])
            .gives(&[R::Heat(F::Korea, 16), R::Gain(E::Tension, 3), R::Gain(E::Cash, 30), R::Infamy(6), R::Toward("JPN", -8), R::Toward("USA", -6)]).lean(3),
        focus("prk_lips_teeth", WOR, "Lips and Teeth", "handshake", 110, "When the lips are gone, the teeth are cold, says the older brother, checking the bill.").all(&["foreign_service"])
            .gives(&[R::Treaty("CHN", D::Research, D::Energy), R::Toward("CHN", 8), R::Gain(E::EnergyCapacity, 3)]).lean(8),
        focus("prk_abducted", WOR, "The Names on the List", "envelope", 130, "Thirteen people taken from foreign beaches. Tell the families the truth.").any(&["prk_2", "summit_circuit"])
            .gives(&[R::Toward("JPN", 16), R::Infamy(-6), R::Group(G::Security, -6), R::Embassy("JPN")]),
        focus("prk_singapore", WOR, "Two Chairs and Twelve Flags", "chats", 170, "The handshake lasts thirteen seconds. The preparations took seventy years.").any(&["prk_2", "prk_brink"]).needs(&[C::Year(2010)])
            .gives(&[R::Toward("USA", 22), R::Talks(F::Korea, 18), R::Gain(E::Prestige, 8), R::Embassy("USA")]),
        mission("prk_peace_treaty", WOR, "The War Is Over", "dove", "See the Korean dispute cool below twenty-five, or settled.").any(&["prk_2", "prk_singapore"])
            .needs(&[C::Quiet(F::Korea, 25)]).gives(&[R::Gain(E::Procurement, 12), R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 10)]),
        mission("prk_no_embargo", WOR, "Ships in the Harbour", "boat", "Live without sanctions from any power.").any(&["prk_singapore", "prk_abducted"])
            .needs(&[C::NoSanctions]).gives(&[R::Gain(E::Income, 12), R::Factory(Good::Consumer), R::Gain(E::Approval, 5)]),
        focus("prk_railway", WOR, "The Train to the South", "train", 190, "From Busan to Paris there is one gap in the rails. It is four kilometres wide.").all(&["prk_2"]).needs(&[C::Year(2005)])
            .gives(&[R::Offer("RUS", Pact::Trade), R::Foothold("KOR", 10), R::Tech("trunk_routes"), R::Gain(E::Income, 8)]),
        focus("prk_1", ARM, "Military First", "shield", 130, "The soldier eats first. The song about it has nine verses.").all(&["force_review"]).not(&["prk_swords"])
            .gives(&[R::Gain(E::Army, 9), R::Gain(E::Readiness, 12), R::Group(G::Security, 8), R::Gain(E::PublicMood, -1), R::Spirit("prk_army_first")]).lean(8),
        focus("prk_swords", ARM, "Soldiers Build Houses", "wrench", 130, "A quarter of a million men get trowels and, for the first time, a weekend.").all(&["force_review"]).not(&["prk_1"])
            .gives(&[R::Gain(E::Army, -8), R::Gain(E::Procurement, 10), R::Gain(E::Production, 2), R::Group(G::Security, -7), R::Heat(F::Korea, -6)]),
        focus("prk_catalogue", ARM, "The Travelling Salesman", "package", 130, "A cargo ship changes its name twice on the way.").any(&["prk_1", "prk_brink"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Income, 7), R::Toward("IRN", 8), R::Infamy(5)]),
        focus("prk_keyboard", ARM, "The Keyboard Battalion", "device_mobile", 180, "The country has one cable to the outside. It is very busy at night.").all(&["listening_posts"]).needs(&[C::Year(2009)])
            .gives(&[R::Tech("offensive_cyber"), R::Service(B::CovertAction, 14), R::Gain(E::Income, 6), R::Infamy(4)]),
        focus("prk_mountain_fort", ARM, "The Whole Country a Fortress", "castle_turret", 160, "Every hill has a door.").any(&["prk_1", "joint_command"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Combat, 4), R::Commander]),
        focus("prk_satellite", ARM, "A Song from Orbit", "rocket_launch", 200, "It broadcasts a hymn, says the radio. Nobody else can hear it.").any(&["prk_mountain_fort", "prk_keyboard", "prk_swords"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("satellite_imaging"), R::Gain(E::Prestige, 7), R::Toward("JPN", -6), R::Heat(F::Korea, 5)]),
    ],
    spirits: &[
        spirit("prk_famine", "The Hungry Years", "grains", "The bark is gone from the lower branches.", &[(E::PublicMood, -1), (E::Production, -2)], End::Open).opening(),
        spirit("prk_markets", "The Market Generation", "storefront", "Their mothers fed them, not the state. They remember.", &[(E::Income, 12), (E::PublicMood, 1), (E::Covert, -5)], End::Years(15)),
        spirit("prk_joint_zone", "The Shared Zone", "factory", "Workers from both sides argue about football.", &[(E::Income, 14)], End::While(C::Quiet(F::Korea, 65))),
        spirit("prk_army_first", "The Army Comes First", "medal", "The tractor factory makes something else now.", &[(E::Combat, 4), (E::Income, -8)], End::Rule),
        spirit("prk_morning", "The First Morning", "door_open", "People speak loudly in the street, just to hear it.", &[(E::PublicMood, 3), (E::EnvoyEffect, 10)], End::While(C::Elected)),
    ],
    letters: &[
        letter("prk_apology", "Kindling", "Crowds burn worthless banknotes in the market squares. In one town they stoned an official.", &[
            ("Apologise. It has never been done", &[R::Unrest(-8), R::Gain(E::Cash, -20), R::Loyalty(-4), R::Gain(E::Approval, 4)]),
            ("Find someone to blame", &[R::Unrest(4), R::Loyalty(5), R::Infamy(3)]),
        ]),
        letter("prk_uncle", "A Relative Claps Too Slowly", "At the congress one senior relative of the heir applauded with one hand in his pocket.", &[
            ("Send him to run a farm", &[R::Loyalty(-3), R::Succession(5)]),
            ("Have him led out of the hall", &[R::Loyalty(8), R::Succession(10), R::Toward("CHN", -10), R::Infamy(5)]),
        ]),
    ],
};
