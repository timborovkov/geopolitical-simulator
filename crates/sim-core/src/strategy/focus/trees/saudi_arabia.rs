//! Saudi Arabia. Background: the largest known oil reserves, an ageing leadership, an
//! absolute monarchy resting on family, clergy and handouts, a very young population,
//! many foreign workers, desert farming on ancient water, and a tense Gulf.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "SAU",
    motto: "An oil monarchy preparing for change",
    limbs: ["Oil and Economy", "Faith and Society", "The Throne", "Foreign Policy", "Defence"],
    trunk: [
        local("Budget Stabilisation", "Rebuild state finances after the oil price collapse of 1998.", &[]),
        local("Power Grid Expansion", "Add generating capacity to meet demand for cooling and new industry.", &[]),
        local("Desert Wheat Programme", "Support wheat farming with groundwater from deep reserves.", &[]),
        local("Petrochemical Expansion", "Turn more crude oil into chemicals and plastics for export.", &[R::Factory(Good::Chemicals)]),
        local("Royal Audiences", "Hold regular audiences where citizens can present requests to the ruler.", &[]),
        local("Civil Service Discipline", "Improve attendance, recruitment and performance in government offices.", &[]),
        local("Public Benefits Guarantee", "Maintain free health care, low taxes and cheap fuel.", &[]),
        local("Embassy Expansion", "Expand diplomatic staff and official visits.", &[]),
        local("Custodian of the Holy Cities", "Use the annual pilgrimage to strengthen ties with Muslim countries.", &[R::Region("south_asia", 2), R::Region("north_africa", 2)]),
        local("Informant Network", "Improve the collection and checking of reports from human sources.", &[R::Service(B::HumanSources, 5)]),
        local("Equipment Readiness Review", "Train crews and technicians for advanced aircraft already purchased.", &[]),
        local("Joint Services Command", "Coordinate the separate armed services under one command.", &[]),
    ],
    late: super::late::SAU,
    own: &[
        focus("sau_1", ECO, "Oil Market Influence", "lightning", 130, "Use spare production capacity to influence world oil prices.").all(&["growth_compact"])
            .gives(&[R::Spirit("sau_swing"), R::Factory(Good::Oil)]).lean(12),
        focus("sau_high_price", ECO, "High Oil Price Policy", "trend_up", 100, "Limit production to raise income, straining relations with importing countries.").all(&["sau_1"]).not(&["sau_full_taps"])
            .gives(&[R::Gain(E::Income, 16), R::Toward("USA", -8), R::Toward("JPN", -6), R::Toward("RUS", 6), R::Toward("IRN", 5)]),
        focus("sau_full_taps", ECO, "Maximum Oil Production", "drop", 100, "Increase output to win market share and put pressure on rival producers.").all(&["sau_1"]).not(&["sau_high_price"])
            .gives(&[R::Factory(Good::Oil), R::Factory(Good::Oil), R::Toward("USA", 8), R::Toward("IRN", -10), R::Toward("RUS", -8)]),
        focus("sau_sea_water", ECO, "Seawater Desalination", "waves", 160, "Build desalination plants and pipelines for cities and farms.").all(&["energy_security"])
            .gives(&[R::Tech("drip_irrigation"), R::Project("desalination_works"), R::Gain(E::FoodCapacity, 4)]).lean(8),
        focus("sau_gas_law", ECO, "Foreign Gas Investment", "handshake", 130, "Invite American companies to develop natural gas under state supervision.").all(&["energy_security"])
            .gives(&[R::Factory(Good::Gas), R::Treaty("USA", D::Energy, D::Investment), R::Tech("horizontal_drilling")]),
        focus("sau_beyond", ECO, "Economic Diversification", "eye", 200, "Invest heavily in services and machinery to reduce dependence on oil.").any(&["sau_high_price", "sau_full_taps", "export_offensive"]).needs(&[C::Year(2010)])
            .gives(&[R::Spirit("sau_vision"), R::Factory(Good::Services), R::Factory(Good::Machinery), R::Gain(E::Cash, -50)]).lean(8),
        focus("sau_line_city", ECO, "Planned Desert City", "buildings", 220, "Build a new city and port in the north-west, at very high cost.").all(&["sau_beyond"]).needs(&[C::Year(2018)])
            .gives(&[R::Project("great_port"), R::Tech("modular_construction"), R::Gain(E::Prestige, 6), R::Gain(E::Cash, -60)]),
        focus("sau_sun_export", ECO, "Solar and Hydrogen Exports", "leaf", 200, "Use desert land for solar power and hydrogen production.").all(&["sau_sea_water"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("cheap_solar"), R::Tech("green_hydrogen"), R::Gain(E::EnergyCapacity, 7)]),
        mission("sau_barrel_king", ECO, "Leading Oil Exporter", "gas_pump", "Bring the oil industry to level fifty-two and sell more abroad than you buy.").all(&["sau_1"])
            .needs(&[C::Industry(Good::Oil, 52), C::Exports(Good::Oil)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::InfluenceGain, 5)]),
        focus("sau_local_jobs", SOC, "National Hiring Policy", "hard_hat", 130, "Replace foreign staff with Saudi workers, over business objections.").all(&["social_contract"]).not(&["sau_guest_hands"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Law(S::ClosedBorders), R::Group(G::Business, -7), R::Unrest(-4)]).lean(4),
        focus("sau_guest_hands", SOC, "Migrant Worker Rights", "handshake", 130, "End employers' control over passports and allow supervised workplace representation.").all(&["social_contract"]).not(&["sau_local_jobs"])
            .gives(&[R::Law(S::OfficialUnions), R::World(4), R::Factory(Good::Consumer), R::Group(G::Business, -4), R::Region("south_asia", 3)]),
        focus("sau_clergy", SOC, "Clerical Partnership", "book", 100, "Give religious scholars authority over schools and public morals in return for support.").all(&["social_contract"]).not(&["sau_cinema"])
            .gives(&[R::Law(S::FaithSchools), R::Group(G::Faith, 10), R::Loyalty(6), R::Group(G::Professionals, -5), R::Wing(Wing::OldGuard, 6)]),
        focus("sau_cinema", SOC, "Social Liberalisation", "television", 140, "Permit cinemas, concerts and mixed audiences, against clerical opposition.").all(&["social_contract"]).not(&["sau_clergy"])
            .gives(&[R::Spirit("sau_loosening"), R::Group(G::Faith, -11), R::Group(G::Professionals, 8), R::Wing(Wing::Reform, 7), R::Letter("sau_fatwa", 150)]),
        focus("sau_women_drive", SOC, "Women's Right to Drive", "steering_wheel", 120, "Lift the driving ban to improve women's access to work.").any(&["sau_cinema", "sau_beyond"]).needs(&[C::Year(2005)])
            .gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5), R::Group(G::Faith, -6), R::Gain(E::PublicMood, 1)]),
        focus("sau_scholars", SOC, "Foreign Scholarships", "graduation", 150, "Pay for large numbers of students to attend universities abroad.").any(&["sau_clergy", "sau_cinema"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 4), R::Tech("open_universities")]),
        focus("sau_allegiance", STA, "Allegiance Council", "users_four", 130, "Create a council of princes to choose heirs by agreed rules.").all(&["open_government"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).not(&["sau_one_heir"])
            .gives(&[R::Succession(25), R::Wing(Wing::Centre, 6), R::Loyalty(5)]).lean(8),
        focus("sau_one_heir", STA, "Anti-Corruption Purge", "crown", 110, "Detain rival princes and businessmen, seize assets and strengthen the crown prince.").all(&["open_government"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).not(&["sau_allegiance"])
            .gives(&[R::Gain(E::Cash, 50), R::Succession(12), R::Loyalty(-10), R::Wing(Wing::Reform, 8), R::Group(G::Business, -7), R::Infamy(3)]),
        focus("sau_shura", STA, "Consultative Council Reform", "chats", 140, "Let the appointed council question ministers and review laws.").any(&["sau_allegiance", "sau_one_heir"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(8), R::Group(G::Professionals, 5)]),
        focus("sau_charter", STA, "Constitutional Monarchy", "scroll", 190, "Transfer legislative power to an elected parliament, weakening the royal family.").all(&["sau_shura"]).open(&[C::Rule(&[Regime::AbsoluteMonarchy])]).needs(&[C::Year(2008), C::Legitimacy(45)])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Loyalty(-14), R::Unrest(5)]).lean(-14),
        focus("sau_first_vote", STA, "First National Election", "megaphone", 110, "Permit campaigns, licensed newspapers and competitive voting.").open(&[C::Elected])
            .gives(&[R::Legitimacy(10), R::Law(S::LicensedPress), R::Spirit("sau_new_house")]).lean(12),
        focus("sau_colonels", STA, "End of the Monarchy", "siren", 80, "Replace the royal family with a security government.").open(&[C::Rule(&[Regime::Military, Regime::Theocracy, Regime::Personalist, Regime::SingleParty])])
            .gives(&[R::Law(S::NationalPolice), R::Loyalty(10), R::Unrest(-6), R::Toward("USA", -8)]),
        focus("sau_2", WOR, "Regional Mediation", "handshake", 120, "Use private talks and financial aid to settle disputes in the Middle East.").all(&["foreign_service"])
            .gives(&[R::Region("middle_east", 6), R::Talks(F::Levant, 10), R::Gain(E::EnvoyEffect, 6)]).lean(10),
        focus("sau_peace_plan", WOR, "Arab Peace Plan", "dove", 150, "Offer Israel recognition in return for withdrawal and a Palestinian state.").all(&["sau_2"]).not(&["sau_quiet_friend"])
            .gives(&[R::Talks(F::Levant, 20), R::Heat(F::Levant, -12), R::Gain(E::Prestige, 6), R::Toward("USA", 5)]).lean(5),
        focus("sau_quiet_friend", WOR, "Secret Contact with Israel", "eye_slash", 140, "Cooperate discreetly against Iran, at the risk of criticism at home and in the region.").all(&["sau_2"]).not(&["sau_peace_plan"])
            .gives(&[R::Foothold("ISR", 14), R::Service(B::Signals, 10), R::Toward("IRN", -8), R::Group(G::Faith, -6), R::Region("middle_east", -2)]),
        focus("sau_gulf_calm", WOR, "Rapprochement with Tehran", "handshake", 140, "Restore dialogue with Iran to reduce tension in the Gulf.").all(&["summit_circuit"]).not(&["sau_gulf_rival"])
            .gives(&[R::Toward("IRN", 14), R::Heat(F::Gulf, -14), R::Talks(F::Gulf, 14), R::Embassy("IRN")]).lean(2),
        focus("sau_gulf_rival", WOR, "Containment of Iran", "shield", 120, "Support regional allies against Iranian influence, raising tension in the Gulf.").all(&["summit_circuit"]).not(&["sau_gulf_calm"])
            .gives(&[R::Rivalry("IRN"), R::Heat(F::Gulf, 10), R::Foothold("BHR", 14), R::Foothold("YEM", 10), R::Toward("USA", 8)]),
        mission("sau_peninsula", WOR, "Arabian Leadership", "map", "Hold five Middle Eastern states in the sphere.").all(&["sau_2"])
            .needs(&[C::Region("middle_east", 5)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::InfluenceGain, 5), R::Region("middle_east", 4)]),
        focus("sau_look_east", WOR, "Asian Energy Partnerships", "globe", 160, "Build long-term oil and investment ties with China and India.").any(&["sau_high_price", "sau_gulf_calm", "sau_quiet_friend"]).needs(&[C::Year(2006)])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("CHN", D::Energy, D::Technology), R::Offer("IND", Pact::Trade), R::Toward("USA", -4)]),
        focus("sau_3", ARM, "Air Defence Procurement", "airplane", 160, "Buy advanced aircraft, training and support from the United States.").all(&["force_review"])
            .gives(&[R::Gain(E::Air, 12), R::Treaty("USA", D::Investment, D::Arms), R::Gain(E::Procurement, 3)]).lean(8),
        focus("sau_american_roof", ARM, "American Security Alliance", "shield_star", 130, "Seek a formal alliance with Washington, over religious objections.").all(&["sau_3"]).not(&["sau_own_shield"])
            .gives(&[R::Offer("USA", Pact::Alliance), R::Group(G::Faith, -8), R::Toward("IRN", -6)]),
        focus("sau_own_shield", ARM, "Independent Defence", "castle_turret", 170, "Reduce reliance on American forces through conscription and domestic arms production.").all(&["sau_3"]).not(&["sau_american_roof"])
            .gives(&[R::Law(S::NationalService), R::Factory(Good::Arms), R::Gain(E::Army, 9), R::Group(G::Faith, 5), R::Toward("USA", -5)]),
        focus("sau_border_war", ARM, "Southern Border Defence", "barricade", 150, "Build barriers and surveillance along the border with Yemen.").any(&["sau_american_roof", "sau_own_shield"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Service(B::Analysis, 8), R::Commander]),
        focus("sau_drones", ARM, "Anti-Drone Defence", "drone", 200, "Protect oil facilities and cities against drones and missiles.").all(&["sau_border_war"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("missile_defence"), R::Tech("drone_nets"), R::Gain(E::Combat, 3)]),
    ],
    spirits: &[
        spirit("sau_lean_years", "Low Oil Income", "trend_down", "The recent price collapse has strained the national budget.", &[(E::Income, -8)], End::Years(4)).opening(),
        spirit("sau_swing", "Oil Market Leverage", "gauge", "Spare production capacity gives the kingdom influence over oil prices.", &[(E::InfluenceGain, 6), (E::Income, 6)], End::While(C::Exports(Good::Oil))),
        spirit("sau_vision", "Economic Transformation", "eye", "Large public projects create new industries and private work.", &[(E::Production, 3), (E::Income, 6)], End::Years(12)),
        spirit("sau_loosening", "Social Reform", "music", "Wider access to entertainment and work changes public life.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(12)),
        spirit("sau_new_house", "Representative Government", "house", "Public debate and elections strengthen confidence.", &[(E::PublicMood, 1), (E::EnvoyEffect, 6)], End::While(C::Elected)),
    ],
    letters: &[
        letter("sau_fatwa", "Clerics Condemn Cinemas", "A prominent preacher has condemned the cinema policy before a large congregation.", &[
            ("Seek an agreement with him", &[R::Group(G::Faith, 5), R::Gain(E::Influence, -8)]),
            ("Ban him from preaching", &[R::Group(G::Faith, -7), R::Unrest(5), R::Wing(Wing::Reform, 5)]),
        ]),
    ],
};
