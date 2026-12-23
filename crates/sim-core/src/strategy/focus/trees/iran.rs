//! Iran. Background: a reformist president beside a powerful clerical leadership, a very
//! young population, large oil and gas reserves, sanctions from the United States, an
//! active guard corps and a disputed nuclear programme, which this plan leaves alone.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IRN",
    motto: "Three thousand years of patience, some of it left",
    limbs: ["Oil and Bazaar", "The Young and the Pious", "The Two Governments", "Neighbours and Far Friends", "Guards and Soldiers"],
    trunk: [
        local("The Third Plan", "Fewer subsidies, more factories, the same traffic.", &[]),
        local("The Shared Gas Field", "The neighbour across the water drinks from the same glass, faster.", &[R::Factory(Good::Gas)]),
        local("Water for the Plateau", "Tunnels dug by hand two thousand years ago still run. Copy them.", &[]),
        local("Carpets, Pistachios, Cement", "The buyers would come if the banks could answer.", &[R::Factory(Good::Chemicals)]),
        local("Letters to the President", "They arrive by the sack. Some are poems.", &[]),
        local("The Charity Accounts", "One fifth of the economy belongs to foundations nobody audits.", &[]),
        local("Two Thirds Under Thirty", "They want jobs, music and to be left alone.", &[]),
        local("The Patient Negotiators", "They were haggling when Rome was a village.", &[]),
        local("An Invitation to Isfahan", "Blue domes make even ministers whisper.", &[R::Region("eurasia", 2)]),
        local("The Bazaar Listens", "Every rumour is sold twice.", &[R::Service(B::HumanSources, 6)]),
        local("Lessons of the Long War", "Eight years, a million casualties, and spare parts made in a garage.", &[]),
        local("Two Armies, One Map", "The regulars and the guards share a building, reluctantly.", &[]),
    ],
    late: super::late::IRN,
    own: &[
        focus("irn_spring", STA, "The Newspapers of Spring", "newspaper", 110, "Eighteen new titles. Fourteen will be banned and reopen under other names.").all(&["open_government"]).not(&["irn_principles"])
            .gives(&[R::Law(S::FreePress), R::Wing(Wing::Reform, 9), R::Group(G::Civic, 8), R::Loyalty(-7), R::Letter("irn_dormitory", 160)]),
        focus("irn_principles", STA, "Return to Principles", "book", 100, "The revolution was not about the price of melons.").all(&["open_government"]).not(&["irn_spring"])
            .gives(&[R::Law(S::StatePress), R::Wing(Wing::OldGuard, 9), R::Loyalty(8), R::Group(G::Civic, -8), R::Group(G::Faith, 5)]),
        focus("irn_elected_power", STA, "Let the Elected Decide", "scroll", 150, "Two bills. One limits the vetting of candidates. The vetters will vote on it.").all(&["irn_spring"]).open(&[C::Rule(&[Regime::Theocracy])])
            .gives(&[R::Legitimacy(9), R::Law(S::NationalPolice), R::Loyalty(-8), R::Wing(Wing::Reform, 6)]),
        focus("irn_guardianship", STA, "The Experts Prepare", "users_four", 130, "Eighty-six scholars must one day choose one. They would rather not discuss it.").any(&["irn_principles", "irn_spring"]).open(&[C::Rule(&[Regime::Theocracy])])
            .gives(&[R::Succession(24), R::Loyalty(5)]).lean(5),
        focus("irn_referendum", STA, "The Question on the Ballot", "question", 180, "The founders held a vote with two boxes. So could their grandchildren.").all(&["irn_elected_power"]).open(&[C::Rule(&[Regime::Theocracy])]).needs(&[C::Year(2006)])
            .gives(&[R::Law(S::SemiPresidentialRule), R::World(8), R::Loyalty(-16), R::Unrest(8)]).lean(-12),
        focus("irn_guards_state", STA, "The Guards Run the Shop", "medal", 160, "They have the tanks. Now they have the airport, the telephones and the dam.").all(&["irn_principles"]).needs(&[C::Year(2005)])
            .gives(&[R::Spirit("irn_guard_economy"), R::Group(G::Security, 10), R::Group(G::Business, -8), R::Infamy(2)]),
        focus("irn_republic", STA, "The Second Republic", "flag", 110, "New flag, same poets.").open(&[C::Elected])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(10), R::Toward("USA", 14), R::Toward("GBR", 8), R::Spirit("irn_open_garden")]).lean(14),
        focus("irn_peacock", STA, "Uniforms Without Turbans", "siren", 80, "The clerics return to the seminaries. Some of them walk quickly.").open(&[C::Rule(&[Regime::Military, Regime::Personalist, Regime::AbsoluteMonarchy, Regime::SingleParty])])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Faith, -12), R::Loyalty(8), R::Unrest(4)]),
        focus("irn_2", ECO, "Resistance Economy", "factory", 150, "If they will not sell it, make it. If you cannot make it, know a man in Dubai.").all(&["growth_compact"]).not(&["irn_foreign_money"])
            .gives(&[R::Spirit("irn_resist"), R::Law(S::SelfReliance), R::Factory(Good::Machinery), R::Factory(Good::Pharma)]).lean(4),
        focus("irn_foreign_money", ECO, "Contracts in Three Languages", "signature", 140, "Buy-back, joint venture, and a clause about pistachios.").all(&["growth_compact"]).not(&["irn_2"])
            .gives(&[R::Law(S::ManagedTrade), R::Offer("DEU", Pact::Trade), R::Offer("FRA", Pact::Trade), R::Gain(E::Income, 8), R::Loyalty(-4)]),
        focus("irn_petrol", ECO, "Oil at the Table", "receipt", 140, "Petrol costs less than water. Pay people instead of cars.").any(&["irn_2", "irn_foreign_money"])
            .gives(&[R::Gain(E::Income, 14), R::Gain(E::Approval, -3), R::Unrest(5), R::Law(S::SocialInsurance)]),
        focus("irn_refineries", ECO, "Refine It at Home", "gas_pump", 160, "The land of oil queues for petrol from abroad.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Chemicals), R::Gain(E::EnergyCapacity, 5), R::Tech("specialty_chemicals")]).lean(5),
        focus("irn_transit", ECO, "Crossroads of the World", "path", 170, "The Silk Road did not go around. Nor should the railway.").any(&["irn_foreign_money", "export_offensive"])
            .gives(&[R::Tech("container_logistics"), R::Region("eurasia", 4), R::Offer("IND", Pact::Trade), R::Gain(E::Income, 5)]),
        focus("irn_lake", ECO, "The Vanishing Lake", "drop", 190, "Flamingos stand where ferries sailed.").any(&["irn_petrol", "harvest_guarantee"]).needs(&[C::Year(2010)])
            .gives(&[R::Law(S::CleanAir), R::Project("desalination_works"), R::Tech("drip_irrigation"), R::Unrest(-4)]),
        focus("irn_knowledge", ECO, "Knowledge-Based", "atom", 180, "Sixty engineers in every hundred leave. Give forty a reason to stay.").any(&["irn_petrol", "irn_refineries"]).needs(&[C::Year(2010)])
            .gives(&[R::Gain(E::Research, 5), R::Factory(Good::Electronics), R::Tech("microelectronics")]),
        focus("irn_women", SOC, "The Majority on Campus", "graduation", 140, "Six in ten students are women. The rules were written by the other four.").all(&["social_contract"]).not(&["irn_patrols"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 7), R::Group(G::Faith, -6)]),
        focus("irn_patrols", SOC, "The Patrol on the Corner", "eye", 100, "White vans, green signs, girls who cross the street.").all(&["social_contract"]).not(&["irn_women"])
            .gives(&[R::Group(G::Faith, 7), R::Group(G::Security, 5), R::Gain(E::PublicMood, -1), R::Letter("irn_headscarf", 1500), R::Loyalty(5)]),
        focus("irn_villages", SOC, "Clinics on the Plateau", "first_aid", 130, "A health worker for every village: the revolution's best idea.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Tech("universal_vaccination"), R::Group(G::Farmers, 6)]).lean(6),
        focus("irn_cinema", SOC, "Films About Shoes", "television", 100, "A lost pair of trainers wins prizes from Venice to Seoul.").any(&["irn_women", "irn_1"])
            .gives(&[R::Gain(E::Prestige, 5), R::World(3), R::Factory(Good::Services)]),
        focus("irn_1", WOR, "Dialogue Among Civilisations", "handshake", 130, "Quote a poet, then propose a trade agreement.").all(&["foreign_service"]).not(&["irn_3"])
            .gives(&[R::World(4), R::Toward("DEU", 8), R::Toward("FRA", 8), R::Toward("GBR", 8), R::Heat(F::Gulf, -10)]).lean(6),
        focus("irn_3", WOR, "Axis of Friends", "target", 140, "Money, rockets and sermons for friends in awkward places.").all(&["foreign_service"]).not(&["irn_1"])
            .gives(&[R::Foothold("LBN", 14), R::Foothold("SYR", 12), R::Foothold("IRQ", 10), R::Heat(F::Levant, 10), R::Infamy(4), R::Toward("USA", -10)]).lean(4),
        focus("irn_great_deal", WOR, "The Longest Negotiation", "scroll", 190, "Nineteen days in a hotel. The pens run out before the arguments.").all(&["irn_1"]).needs(&[C::Year(2005)])
            .gives(&[R::Toward("USA", 20), R::Embassy("USA"), R::Heat(F::Gulf, -12), R::Loyalty(-6), R::Gain(E::Prestige, 5)]),
        mission("irn_free_trade", WOR, "The Banks Answer the Phone", "bank", "Live without sanctions from any power.").any(&["irn_great_deal", "irn_foreign_money"])
            .needs(&[C::NoSanctions]).gives(&[R::Spirit("irn_reconnected"), R::Gain(E::Approval, 5)]),
        focus("irn_land_bridge", WOR, "The Road to the Sea", "path", 170, "By lorry from Tehran to the Mediterranean, with many checkpoints and few questions.").all(&["irn_3"]).needs(&[C::Foothold("IRQ", 25)])
            .gives(&[R::Region("middle_east", 5), R::Heat(F::Levant, 8), R::Toward("SAU", -8), R::Service(B::CovertAction, 10)]),
        focus("irn_riyadh", WOR, "Prayer Rugs in Riyadh", "peace", 140, "They agree on the direction of prayer. It is a start.").all(&["summit_circuit"])
            .gives(&[R::Toward("SAU", 16), R::Talks(F::Gulf, 16), R::Heat(F::Gulf, -8), R::Embassy("SAU")]),
        focus("irn_look_east", WOR, "Look to the East", "globe", 160, "The West lectures. The East buys.").any(&["irn_3", "irn_2"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("RUS", D::Trade, D::Arms), R::Toward("IND", 6)]).lean(4),
        mission("irn_crescent", WOR, "Friends from Herat to Beirut", "map", "Hold three Middle Eastern states in the sphere.").any(&["irn_3", "irn_riyadh"])
            .needs(&[C::Region("middle_east", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Covert, 8)]),
        focus("irn_missiles", ARM, "Rockets Instead of Aircraft", "rocket", 150, "No one sells them jets. Physics is free.").all(&["force_review"])
            .gives(&[R::Gain(E::Combat, 4), R::Factory(Good::Arms), R::Heat(F::Gulf, 6), R::Doctrine(Doctrine::Firepower)]).lean(8),
        focus("irn_small_boats", ARM, "Wasps in the Strait", "boat", 130, "A third of the world's oil passes a very narrow door.").all(&["irn_missiles"]).not(&["irn_regulars"])
            .gives(&[R::Gain(E::Navy, 10), R::Heat(F::Gulf, 8), R::Toward("USA", -6), R::Gain(E::Procurement, 4)]),
        focus("irn_regulars", ARM, "Soldiers, Not Preachers", "medal", 140, "Put the regular army first, and the promotions board above the pulpit.").all(&["joint_command"]).not(&["irn_small_boats"])
            .gives(&[R::Law(S::NationalService), R::Commander, R::Gain(E::Army, 7), R::Group(G::Security, -4), R::Toward("SAU", 4)]),
        focus("irn_mower", ARM, "The Flying Lawnmower", "drone", 180, "It is slow, loud and costs less than the thing that shoots it down.").any(&["irn_small_boats", "irn_regulars"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Treaty("RUS", D::Arms, D::Technology), R::Gain(E::Air, 8), R::Infamy(3)]),
    ],
    spirits: &[
        spirit("irn_restless", "A Restless Generation", "student", "Satellite dishes hide under the washing.", &[(E::PublicMood, -1)], End::Years(5)).opening(),
        spirit("irn_guard_economy", "The Guards' Economy", "medal", "The builder, the banker and the customs man all have the same haircut.", &[(E::Covert, 10), (E::Procurement, 5), (E::Income, -6)], End::Rule),
        spirit("irn_open_garden", "The Garden Gate Opens", "door_open", "Taxis play music with the windows down.", &[(E::PublicMood, 2), (E::EnvoyEffect, 8)], End::While(C::Elected)),
        spirit("irn_resist", "Resistance Economy", "factory", "The car is thirty years old in design and new this morning.", &[(E::Production, 3), (E::Income, -4), (E::Covert, 6)], End::Years(12)),
        spirit("irn_reconnected", "Reconnected", "wifi_high", "A foreign bank card works, and the shop applauds.", &[(E::Income, 16)], End::While(C::NoSanctions)),
    ],
    letters: &[
        letter("irn_dormitory", "A Raid on a Dormitory", "Men with clubs broke into a student hall at night. By morning the avenue is full.", &[
            ("Punish the raiders", &[R::Group(G::Civic, 7), R::Loyalty(-6), R::Unrest(-4)]),
            ("Blame the students", &[R::Group(G::Civic, -9), R::Loyalty(5), R::Unrest(6), R::Legitimacy(-5)]),
        ]),
        letter("irn_headscarf", "A Name on Every Wall", "A young woman has died after an arrest over her scarf. Her name is written on walls in every city.", &[
            ("Withdraw the patrols", &[R::Unrest(-8), R::Group(G::Faith, -7), R::Gain(E::PublicMood, 1), R::Loyalty(-5)]),
            ("Hold the line", &[R::Unrest(12), R::Legitimacy(-10), R::World(-4), R::Infamy(4)]),
        ]),
    ],
};
