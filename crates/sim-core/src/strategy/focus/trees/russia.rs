//! Russia. Background: an acting president on New Year's Day, a default two years old, a war
//! in the north Caucasus, powerful owners of former state firms, unruly regions, and oil
//! prices that are about to matter a great deal. Neighbouring states are independent and
//! their borders are recognised; pressure on them is playable and carries its real price.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "RUS",
    motto: "Eleven time zones, one telephone",
    limbs: ["Oil and Iron", "The People", "The Kremlin", "The Neighbourhood", "The Staff"],
    trunk: [
        local("After the Default", "Pay the wages on time. It has been a while.", &[R::EndSpirit("rus_default")]),
        local("Pipes East and West", "Two directions, two customers, one better price.", &[R::Factory(Good::Gas)]),
        local("Black Earth", "The best soil in the world, and tractors older than their drivers.", &[R::Factory(Good::Grain)]),
        local("Beyond Raw Materials", "Sell something that does not come out of the ground.", &[R::Factory(Good::Steel)]),
        local("The Direct Line", "Four hours on television. The president knows the price of eggs.", &[]),
        local("Inspectors Are Coming", "One set of rules from the Baltic to the Pacific. One set of fines, too.", &[]),
        local("The Unwritten Contract", "We stay out of politics, you keep the lights on.", &[]),
        local("The Old Foreign Ministry", "Seven towers and a long memory.", &[]),
        local("Many Poles", "The world has more than one capital. Repeat until agreed.", &[R::Toward("CHN", 6), R::Toward("IND", 6)]),
        local("The Radio Village", "Birch trees, a fence and a remarkable number of aerials.", &[R::Service(B::HumanSources, 6)]),
        local("Count the Tanks", "On paper, thousands. In the shed, a cat.", &[]),
        local("New Look Army", "Fewer generals, more engines that start.", &[R::Commander]),
    ],
    late: super::late::RUS,
    own: &[
        focus("rus_1", STA, "Vertical of Power", "crown", 120, "Governors, courts and channels learn to look up.").all(&["open_government"]).not(&["rus_federation"])
            .gives(&[R::Gain(E::Administration, 8), R::Law(S::NationalPolice), R::Wing(Wing::OldGuard, 7), R::Group(G::Civic, -7), R::Unrest(-3)]).lean(12),
        focus("rus_federation", STA, "A Federation in Earnest", "map", 140, "Eighty-nine regions with budgets, courts and opinions of their own.").all(&["open_government"]).not(&["rus_1"])
            .gives(&[R::Legitimacy(8), R::Law(S::FreePress), R::Wing(Wing::Reform, 7), R::Group(G::Security, -6)]).lean(-4),
        focus("rus_managed", STA, "Managed Democracy", "eye", 130, "The ballot is printed, the result is resting.").all(&["rus_1"]).open(&[C::Elected]).not(&["rus_rule_law"])
            .gives(&[R::Law(S::ApprovedLists), R::Law(S::StatePress), R::Party(20), R::Legitimacy(-8), R::World(-3)]),
        focus("rus_rule_law", STA, "Judges Without Telephones", "scales", 160, "Cut the line between the court and the ministry.").any(&["rus_1", "rus_federation"]).open(&[C::Elected]).not(&["rus_managed"])
            .gives(&[R::Spirit("rus_courts"), R::Legitimacy(8), R::Group(G::Business, 6), R::Group(G::Security, -6)]),
        focus("rus_strong_hand", STA, "The Strong Hand", "fist", 100, "The constitution is a thin book. Move it to a high shelf.").all(&["rus_managed"])
            .open(&[C::Elected]).gives(&[R::Law(S::PersonalRule), R::Group(G::Security, 8), R::World(-6)]).lean(-14),
        focus("rus_court", STA, "The Inner Circle", "users_four", 110, "Four men, one sauna, all the decisions.").open(&[C::Unelected])
            .gives(&[R::Loyalty(12), R::Succession(12), R::Spirit("rus_vertical"), R::Group(G::Civic, -8)]),
        focus("rus_square", STA, "The Square Is Full", "megaphone", 100, "Songs, thermos flasks and a stage. This time let them speak.").open(&[C::Unelected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Unrest(-10), R::World(6), R::Loyalty(-10)]).lean(-4),
        focus("rus_2", ECO, "Energy Superpower", "lightning", 160, "Whoever warms the kitchen is listened to.").all(&["energy_security"]).not(&["rus_open_fields"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Gas), R::Spirit("rus_tap"), R::Law(S::ExtractFirst), R::Group(G::Business, -4)]).lean(10),
        focus("rus_open_fields", ECO, "Open the Fields", "handshake", 150, "Foreign drills, foreign loans, foreign lawyers.").all(&["energy_security"]).not(&["rus_2"])
            .gives(&[R::Tech("horizontal_drilling"), R::Gain(E::Income, 12), R::Toward("USA", 8), R::Toward("GBR", 6), R::Law(S::OpenTrade)]),
        focus("rus_tycoons", ECO, "A Word with the Owners", "suitcase", 110, "Keep the yachts. Leave the parliament.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Income, 10), R::Group(G::Business, -8), R::Gain(E::Approval, 4), R::Letter("rus_owner", 300)]).lean(8),
        focus("rus_fund", ECO, "Money for a Cold Winter", "vault", 140, "Oil is dear. Put some away before it is not.").any(&["rus_2", "rus_open_fields"])
            .gives(&[R::Spirit("rus_reserve"), R::Gain(E::Income, 5)]).lean(8),
        focus("rus_flat", ECO, "Thirteen Percent", "percent", 90, "A tax so low that people start to pay it.").all(&["growth_compact"])
            .gives(&[R::Law(S::FlatTax), R::Gain(E::Income, 8), R::Group(G::Business, 5)]),
        focus("rus_import_swap", ECO, "Our Own Cheese", "package", 160, "It is not quite the cheese. It is ours.").any(&["rus_2", "rus_court"]).not(&["rus_silicon_forest"]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::ProtectedMarkets), R::Factory(Good::Consumer), R::Factory(Good::Machinery), R::Toward("DEU", -5)]),
        focus("rus_silicon_forest", ECO, "The City in the Birches", "cpu", 170, "Mathematicians who stay at home. A novelty.").any(&["rus_open_fields", "rus_rule_law", "rus_fund"]).not(&["rus_import_swap"]).needs(&[C::Year(2008)])
            .gives(&[R::Gain(E::Research, 5), R::Tech("many_core_processors"), R::Factory(Good::Electronics)]),
        focus("rus_far_east", ECO, "The Other Ocean", "train", 200, "Moscow is seven days away by train. So build here.").any(&["rus_fund", "rus_import_swap"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("great_port"), R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Production, 2)]),
        focus("rus_mothers", SOC, "Capital for Mothers", "heart", 130, "The country loses a town a year. Pay for prams.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 5), R::Gain(E::Cash, -15), R::Law(S::FamilyCare)]).lean(4),
        focus("rus_pensions", SOC, "Pensions on Time", "receipt", 100, "The fifteenth means the fifteenth.").all(&["social_contract"])
            .gives(&[R::Gain(E::Approval, 5), R::Party(10), R::Gain(E::Cash, -15)]),
        focus("rus_north_caucasus", SOC, "Rebuild What Was Shelled", "buildings", 170, "Roads, roofs, courts and an honest count of the missing.").all(&["civil_service"]).not(&["rus_iron_order"])
            .gives(&[R::EndSpirit("rus_mountain_war"), R::Unrest(-6), R::Gain(E::Cash, -25), R::Legitimacy(4)]),
        focus("rus_iron_order", SOC, "A Strongman for the Mountains", "fist", 100, "Quiet, bought from one family. The families of the missing get no answer.").all(&["civil_service"]).not(&["rus_north_caucasus"])
            .gives(&[R::EndSpirit("rus_mountain_war"), R::Infamy(5), R::Group(G::Security, 6), R::Group(G::Civic, -8), R::Legitimacy(-5)]),
        focus("rus_soul", SOC, "Bells and Ballads", "church", 110, "Old songs, old churches, new gold leaf.").any(&["rus_mothers", "rus_pensions"])
            .gives(&[R::Group(G::Faith, 9), R::Party(8), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, -4)]),
        focus("rus_partner", WOR, "A Common European Home", "handshake", 150, "One continent, one gas bill, fewer missiles.").all(&["foreign_service"]).not(&["rus_3"])
            .gives(&[R::Toward("DEU", 10), R::Toward("FRA", 10), R::Offer("DEU", Pact::Nonaggression), R::Heat(F::Balkans, -10), R::Spirit("rus_european")]),
        focus("rus_3", WOR, "Near Abroad", "target", 140, "The neighbours have their own flags. Moscow has their gas meters. They will not thank you.").all(&["foreign_service"]).not(&["rus_partner"])
            .gives(&[R::Region("eurasia", 6), R::Heat(F::Caucasus, 10), R::Region("europe", -3), R::Infamy(3)]).lean(8),
        focus("rus_union", WOR, "A Union of Neighbours", "users_three", 170, "A customs union with one very large member. Entry is voluntary, says the brochure.").all(&["rus_3"])
            .gives(&[R::Region("eurasia", 5), R::Foothold("KAZ", 12), R::Foothold("BLR", 14), R::Factory(Good::Consumer)]),
        mission("rus_circle", WOR, "Commonwealth in More Than Name", "map", "Hold four states of the former union's east in the sphere, by influence.").all(&["rus_union"])
            .needs(&[C::Region("eurasia", 4)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5)]),
        focus("rus_kyiv", WOR, "Leave Kyiv to Kyiv", "door_open", 150, "Sign the border, pay market prices, and mean it.").any(&["rus_partner", "rus_federation"])
            .gives(&[R::Foothold("UKR", 10), R::Region("europe", 4), R::Infamy(-8), R::Toward("USA", 8), R::Group(G::Security, -7)]),
        focus("rus_tighten", WOR, "Pressure on Kyiv", "warning", 140, "Gas cut in January, soldiers on exercise, denials at noon. Ukraine's borders do not change, and the world is watching.").all(&["rus_3"]).not(&["rus_kyiv"]).needs(&[C::Year(2006)])
            .gives(&[R::Claim("UKR"), R::Gain(E::Tension, 5), R::Infamy(10), R::Toward("USA", -14), R::Toward("DEU", -12), R::Toward("GBR", -12), R::Spirit("rus_besieged")]).lean(-6),
        focus("rus_dragon", WOR, "The Bear and the Dragon", "handshake", 150, "Back to back is a good position for two who do not quite trust each other.").all(&["summit_circuit"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("CHN", D::Arms, D::Investment), R::Cohesion(6)]).lean(5),
        focus("rus_warm_water", WOR, "A Friend by the Warm Sea", "anchor", 150, "One pier, one old friend, one foot in the Levant.").any(&["rus_dragon", "rus_3"])
            .gives(&[R::Foothold("SYR", 16), R::Heat(F::Levant, 8), R::Toward("IRN", 8), R::Gain(E::Navy, 5)]),
        focus("rus_little_green", ARM, "Professionals at Last", "shield", 160, "Contracts, night sights and boots of the right size.").all(&["joint_command"]).not(&["rus_mass"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 4), R::Doctrine(Doctrine::Manoeuvre), R::Gain(E::Army, -5)]),
        focus("rus_mass", ARM, "Quantity Has a Quality", "users", 130, "The storehouses are full. Some of it even works.").all(&["force_review"]).not(&["rus_little_green"])
            .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 10), R::Doctrine(Doctrine::Firepower), R::Gain(E::Procurement, 4)]),
        focus("rus_arms_bazaar", ARM, "The Arms Bazaar", "package", 120, "Rugged, cheap, and the manual is in Russian.").all(&["force_review"])
            .gives(&[R::Factory(Good::Arms), R::Treaty("IND", D::Arms, D::Trade), R::Gain(E::Income, 5)]).lean(5),
        focus("rus_troll_barn", ARM, "The Office by the River", "eye", 170, "Young people, night shifts, four hundred invented voters.").all(&["listening_posts"]).needs(&[C::Year(2010)])
            .gives(&[R::Service(B::CovertAction, 14), R::Tech("offensive_cyber"), R::Infamy(4)]),
        focus("rus_arctic", ARM, "The Ice Opens", "sailboat", 210, "Ice-breakers, radar huts and a very short route to everywhere.").any(&["rus_mass", "rus_little_green", "rus_far_east"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Navy, 10), R::Factory(Good::Gas), R::Gain(E::Prestige, 4)]),
        focus("rus_after", STA, "After the Long Reign", "hourglass", 210, "Everyone plans for it. Nobody says so at dinner.").any(&["rus_court", "rus_rule_law", "rus_managed"]).needs(&[C::Year(2020)])
            .gives(&[R::Succession(20), R::Legitimacy(6), R::Gain(E::Administration, 5)]),
    ],
    spirits: &[
        spirit("rus_default", "Memory of the Default", "trend_down", "Savings vanished one Monday. People keep notes in the freezer.", &[(E::Income, -6)], End::Open).opening(),
        spirit("rus_mountain_war", "War in the Mountains", "fire", "Trains go south with soldiers and come back quieter.", &[(E::PublicMood, -1), (E::Procurement, -3)], End::Open).opening(),
        spirit("rus_courts", "Courts That Work", "scales", "A small shopkeeper wins against a governor. It makes the news.", &[(E::Income, 12), (E::PublicMood, 1)], End::While(C::Elected)),
        spirit("rus_vertical", "The Closed Circle", "lock", "Good news travels upward. Bad news waits outside.", &[(E::Covert, 12), (E::PublicMood, -1)], End::Rule),
        spirit("rus_tap", "Hand on the Tap", "gas_pump", "January is a persuasive month.", &[(E::InfluenceGain, 6), (E::Income, 6)], End::While(C::Exports(Good::Gas))),
        spirit("rus_reserve", "The Stabilisation Fund", "vault", "A minister nobody likes says no to everybody.", &[(E::Income, 6), (E::PublicMood, 1)], End::Years(12)),
        spirit("rus_european", "One European Home", "house", "The night train to Paris runs again.", &[(E::Income, 8), (E::EnvoyEffect, 6)], End::While(C::InfamyBelow(25))),
        spirit("rus_besieged", "Besieged Fortress", "castle_turret", "Everyone is against us, says the television, with some relief.", &[(E::PublicMood, 1), (E::Income, -12), (E::Research, -3)], End::Years(12)),
    ],
    letters: &[
        letter("rus_owner", "An Owner Breaks the Deal", "One of the richest men in the country has started to fund newspapers. And parties.", &[
            ("Take the case to court, openly", &[R::Legitimacy(3), R::Group(G::Business, -3)]),
            ("Arrest him on the runway", &[R::Gain(E::Cash, 40), R::Group(G::Business, -10), R::World(-3), R::Group(G::Security, 6)]),
        ]),
    ],
};
