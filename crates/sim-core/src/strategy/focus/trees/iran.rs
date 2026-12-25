//! Iran. Background: a reformist president beside a powerful clerical leadership, a very
//! young population, large oil and gas reserves, sanctions from the United States, an
//! active guard corps and a disputed nuclear programme, which this plan leaves alone.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IRN",
    motto: "An Islamic republic divided over reform",
    limbs: ["Oil and Trade", "Society and Faith", "The Two Governments", "Foreign Policy", "Guards and Soldiers"],
    trunk: [
        local("Third National Plan", "Reduce subsidies and direct investment towards industry.", &[]),
        local("South Pars Gas Field", "Speed up production from the gas field shared with Qatar.", &[R::Factory(Good::Gas)]),
        local("Plateau Water Supply", "Restore traditional underground channels and improve irrigation.", &[]),
        local("Non-Oil Exports", "Expand sales of carpets, pistachios, cement and chemicals.", &[R::Factory(Good::Chemicals)]),
        local("Presidential Petitions", "Give citizens a direct channel for complaints to the president's office.", &[]),
        local("Audit of the Foundations", "Bring large religious foundations under stricter financial supervision.", &[]),
        local("Youth Policy", "Create jobs and services for a population that is mostly under thirty.", &[]),
        local("Diplomatic Corps", "Train experienced negotiators and widen contacts abroad.", &[]),
        local("Isfahan Conferences", "Host regional ministers in Isfahan to improve ties with Eurasia.", &[R::Region("eurasia", 2)]),
        local("Bazaar Informants", "Gather information through merchant and trading networks.", &[R::Service(B::HumanSources, 6)]),
        local("Lessons of the Iraq War", "Apply the experience of the eight-year war to supply and domestic repair.", &[]),
        local("Joint General Staff", "Coordinate the regular army and the Revolutionary Guards under one staff.", &[]),
    ],
    late: super::late::IRN,
    own: &[
        focus("irn_spring", STA, "Press Freedom", "newspaper", 110, "License reformist newspapers and allow criticism, against conservative resistance.").all(&["open_government"]).not(&["irn_principles"])
            .gives(&[R::Law(S::FreePress), R::Wing(Wing::Reform, 9), R::Group(G::Civic, 8), R::Loyalty(-7), R::Letter("irn_dormitory", 160)]),
        focus("irn_principles", STA, "Return to Principles", "book", 100, "Restrict the press and strengthen religious and revolutionary discipline.").all(&["open_government"]).not(&["irn_spring"])
            .gives(&[R::Law(S::StatePress), R::Wing(Wing::OldGuard, 9), R::Loyalty(8), R::Group(G::Civic, -8), R::Group(G::Faith, 5)]),
        focus("irn_elected_power", STA, "Greater Elected Power", "scroll", 150, "Limit the vetting of candidates and strengthen the president, against clerical resistance.").all(&["irn_spring"]).open(&[C::Rule(&[Regime::Theocracy])])
            .gives(&[R::Legitimacy(9), R::Law(S::NationalPolice), R::Loyalty(-8), R::Wing(Wing::Reform, 6)]),
        focus("irn_guardianship", STA, "Leadership Succession Plan", "users_four", 130, "Prepare the Assembly of Experts to choose the next supreme leader.").any(&["irn_principles", "irn_spring"]).open(&[C::Rule(&[Regime::Theocracy])])
            .gives(&[R::Succession(24), R::Loyalty(5)]).lean(5),
        focus("irn_referendum", STA, "Constitutional Referendum", "question", 180, "Let voters decide on a new system of government, risking a break with the clergy.").all(&["irn_elected_power"]).open(&[C::Rule(&[Regime::Theocracy])]).needs(&[C::UnrestAbove(35)])
            .gives(&[R::Law(S::SemiPresidentialRule), R::World(8), R::Loyalty(-16), R::Unrest(8)]).lean(-12),
        focus("irn_guards_state", STA, "Guards' Economic Power", "medal", 160, "Give the Revolutionary Guards control over major contracts and public companies.").all(&["irn_principles"]).needs(&[C::Finished(6)])
            .gives(&[R::Spirit("irn_guard_economy"), R::Group(G::Security, 10), R::Group(G::Business, -8), R::Infamy(2)]),
        focus("irn_republic", STA, "Second Republic", "flag", 110, "Establish competitive elections and repair relations with Western countries.").open(&[C::Elected])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(10), R::Toward("USA", 14), R::Toward("GBR", 8), R::Spirit("irn_open_garden")]).lean(14),
        focus("irn_peacock", STA, "Secular Strongman Rule", "siren", 80, "Remove clerics from government and schools while keeping power in unelected hands.").open(&[C::Rule(&[Regime::Military, Regime::Personalist, Regime::AbsoluteMonarchy, Regime::SingleParty])])
            .gives(&[R::Law(S::NationalSchools), R::Group(G::Faith, -12), R::Loyalty(8), R::Unrest(4)]),
        focus("irn_2", ECO, "Resistance Economy", "factory", 150, "Replace imports with domestic machinery and medicines to withstand sanctions.").all(&["growth_compact"]).not(&["irn_foreign_money"])
            .gives(&[R::Spirit("irn_resist"), R::Law(S::SelfReliance), R::Factory(Good::Machinery), R::Factory(Good::Pharma)]).lean(4),
        focus("irn_foreign_money", ECO, "Foreign Energy Contracts", "signature", 140, "Invite European companies to invest under negotiated contracts, despite hardline objections.").all(&["growth_compact"]).not(&["irn_2"])
            .gives(&[R::Law(S::ManagedTrade), R::Offer("DEU", Pact::Trade), R::Offer("FRA", Pact::Trade), R::Gain(E::Income, 8), R::Loyalty(-4)]),
        focus("irn_petrol", ECO, "Fuel Subsidy Reform", "receipt", 140, "Raise petrol prices and give direct support to households, at the risk of protests.").any(&["irn_2", "irn_foreign_money"])
            .gives(&[R::Gain(E::Income, 14), R::Gain(E::Approval, -3), R::Unrest(5), R::Law(S::SocialInsurance)]),
        focus("irn_refineries", ECO, "Domestic Refining", "gas_pump", 160, "Build refineries to reduce imports of petrol.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Chemicals), R::Gain(E::EnergyCapacity, 5), R::Tech("specialty_chemicals")]).lean(5),
        focus("irn_transit", ECO, "North-South Transport Route", "path", 170, "Link ports and railways to carry trade between India and Eurasia.").any(&["irn_foreign_money", "export_offensive"])
            .gives(&[R::Tech("container_logistics"), R::Region("eurasia", 4), R::Offer("IND", Pact::Trade), R::Gain(E::Income, 5)]),
        focus("irn_lake", ECO, "Lake Urmia Restoration", "drop", 190, "Reduce water use and restore the shrinking salt lake.").any(&["irn_petrol", "harvest_guarantee"]).needs(&[C::Finished(13)])
            .gives(&[R::Law(S::CleanAir), R::Project("desalination_works"), R::Tech("drip_irrigation"), R::Unrest(-4)]),
        focus("irn_knowledge", ECO, "Knowledge Economy", "atom", 180, "Fund electronics and research to keep skilled graduates in the country.").any(&["irn_petrol", "irn_refineries"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Research, 5), R::Factory(Good::Electronics), R::Tech("microelectronics")]),
        focus("irn_women", SOC, "Women in Universities", "graduation", 140, "Widen women's access to higher education and professions, over clerical objections.").all(&["social_contract"]).not(&["irn_patrols"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 7), R::Group(G::Faith, -6)]),
        focus("irn_patrols", SOC, "Morality Patrols", "eye", 100, "Enforce dress and conduct rules in public, at a cost to personal freedom.").all(&["social_contract"]).not(&["irn_women"])
            .gives(&[R::Group(G::Faith, 7), R::Group(G::Security, 5), R::Gain(E::PublicMood, -1), R::Letter("irn_headscarf", 1500), R::Loyalty(5)]),
        focus("irn_villages", SOC, "Rural Health Network", "first_aid", 130, "Expand village clinics and vaccination.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Tech("universal_vaccination"), R::Group(G::Farmers, 6)]).lean(6),
        focus("irn_cinema", SOC, "Iranian Cinema", "television", 100, "Support film-makers and promote Iranian cinema at international festivals.").any(&["irn_women", "irn_1"])
            .gives(&[R::Gain(E::Prestige, 5), R::World(3), R::Factory(Good::Services)]),
        focus("irn_1", WOR, "Dialogue Among Civilisations", "handshake", 130, "Use cultural and political dialogue to improve relations with Europe.").all(&["foreign_service"]).not(&["irn_3"])
            .gives(&[R::World(4), R::Toward("DEU", 8), R::Toward("FRA", 8), R::Toward("GBR", 8), R::Heat(F::Gulf, -10)]).lean(6),
        focus("irn_3", WOR, "Regional Allies Network", "target", 140, "Fund and arm allied groups in Lebanon, Syria and Iraq, raising tension with Washington.").all(&["foreign_service"]).not(&["irn_1"])
            .gives(&[R::Foothold("LBN", 14), R::Foothold("SYR", 12), R::Foothold("IRQ", 10), R::Heat(F::Levant, 10), R::Infamy(4), R::Toward("USA", -10)]).lean(4),
        focus("irn_great_deal", WOR, "Nuclear Agreement", "scroll", 190, "Negotiate limits on the nuclear programme in return for better relations and trade.").all(&["irn_1"]).needs(&[C::Any(&[C::Friend("USA", -45), C::Friend("FRA", 5)])])
            .gives(&[R::Toward("USA", 20), R::Embassy("USA"), R::Heat(F::Gulf, -12), R::Loyalty(-6), R::Gain(E::Prestige, 5)]),
        mission("irn_free_trade", WOR, "End of Sanctions", "bank", "Live without sanctions from any power.").any(&["irn_great_deal", "irn_foreign_money"])
            .needs(&[C::NoSanctions]).gives(&[R::Spirit("irn_reconnected"), R::Gain(E::Approval, 5)]),
        focus("irn_land_bridge", WOR, "Land Route to the Levant", "path", 170, "Secure a route through Iraq and Syria for trade and support to allies.").all(&["irn_3"]).needs(&[C::Foothold("IRQ", 25)])
            .gives(&[R::Region("middle_east", 5), R::Heat(F::Levant, 8), R::Toward("SAU", -8), R::Service(B::CovertAction, 10)]),
        focus("irn_riyadh", WOR, "Rapprochement with Riyadh", "peace", 140, "Reopen direct talks with Saudi Arabia to reduce tension in the Gulf.").all(&["summit_circuit"])
            .gives(&[R::Toward("SAU", 16), R::Talks(F::Gulf, 16), R::Heat(F::Gulf, -8), R::Embassy("SAU")]),
        focus("irn_look_east", WOR, "Look East Policy", "globe", 160, "Expand trade and arms ties with China, Russia and India.").any(&["irn_3", "irn_2"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("RUS", D::Trade, D::Arms), R::Toward("IND", 6)]).lean(4),
        mission("irn_crescent", WOR, "Regional Influence Network", "map", "Hold three Middle Eastern states in the sphere.").any(&["irn_3", "irn_riyadh"])
            .needs(&[C::Region("middle_east", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Covert, 8)]),
        focus("irn_missiles", ARM, "Ballistic Missile Force", "rocket", 150, "Build missiles to compensate for an ageing air force.").all(&["force_review"])
            .gives(&[R::Gain(E::Combat, 4), R::Factory(Good::Arms), R::Heat(F::Gulf, 6), R::Doctrine(Doctrine::Firepower)]).lean(8),
        focus("irn_small_boats", ARM, "Fast Attack Boats", "boat", 130, "Use small armed boats to threaten shipping in the Strait of Hormuz.").all(&["irn_missiles"]).not(&["irn_regulars"])
            .gives(&[R::Gain(E::Navy, 10), R::Heat(F::Gulf, 8), R::Toward("USA", -6), R::Gain(E::Procurement, 4)]),
        focus("irn_regulars", ARM, "Regular Army First", "medal", 140, "Give the professional army priority in funding and appointments over the Guards.").all(&["joint_command"]).not(&["irn_small_boats"])
            .gives(&[R::Law(S::NationalService), R::Commander, R::Gain(E::Army, 7), R::Group(G::Security, -4), R::Toward("SAU", 4)]),
        focus("irn_mower", ARM, "Low-Cost Attack Drones", "drone", 180, "Produce cheap long-range drones and share the technology with Russia.").any(&["irn_small_boats", "irn_regulars"]).needs(&[C::Finished(15)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Treaty("RUS", D::Arms, D::Technology), R::Gain(E::Air, 8), R::Infamy(3)]),
    ],
    spirits: &[
        spirit("irn_restless", "Discontented Youth", "student", "Young people want jobs, cultural freedom and access to foreign media.", &[(E::PublicMood, -1)], End::Years(5)).opening(),
        spirit("irn_guard_economy", "Guards' Economy", "medal", "Companies tied to the Guards crowd out private business.", &[(E::Covert, 10), (E::Procurement, 5), (E::Income, -6)], End::Rule),
        spirit("irn_open_garden", "Political Opening", "door_open", "Greater freedom improves daily life and relations abroad.", &[(E::PublicMood, 2), (E::EnvoyEffect, 8)], End::While(C::Elected)),
        spirit("irn_resist", "Import Replacement", "factory", "Domestic production replaces foreign goods, though often at higher cost.", &[(E::Production, 3), (E::Income, -4), (E::Covert, 6)], End::Years(12)),
        spirit("irn_reconnected", "Restored Banking Links", "wifi_high", "International payments and trade are working again.", &[(E::Income, 16)], End::While(C::NoSanctions)),
    ],
    letters: &[
        letter("irn_dormitory", "Raid on a Student Dormitory", "Vigilantes attacked a student dormitory during the night, and protests have begun.", &[
            ("Prosecute the attackers", &[R::Group(G::Civic, 7), R::Loyalty(-6), R::Unrest(-4)]),
            ("Blame the students", &[R::Group(G::Civic, -9), R::Loyalty(5), R::Unrest(6), R::Legitimacy(-5)]),
        ]),
        letter("irn_headscarf", "Death in Custody", "A young woman has died after arrest by the morality patrol. Protests have spread nationwide.", &[
            ("Withdraw the patrols", &[R::Unrest(-8), R::Group(G::Faith, -7), R::Gain(E::PublicMood, 1), R::Loyalty(-5)]),
            ("Suppress the protests", &[R::Unrest(12), R::Legitimacy(-10), R::World(-4), R::Infamy(4)]),
        ]),
    ],
};
