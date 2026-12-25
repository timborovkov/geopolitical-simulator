//! India. Background: the largest electorate, a coalition government, a young population,
//! half-opened markets, a rising software trade, weak roads and power, recent nuclear tests
//! and an unsettled dispute over Kashmir.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IND",
    motto: "The largest democracy, growing unevenly",
    limbs: ["Economy and Infrastructure", "Society", "The House", "Foreign Policy", "Defence"],
    trunk: [
        local("End of the Licence System", "Cut the permits needed to open or expand a business.", &[]),
        local("Village Electrification", "Connect rural households to a reliable electricity supply.", &[]),
        local("Second Green Revolution", "Improve seeds, irrigation and grain storage to raise harvests.", &[R::Tech("drip_irrigation")]),
        local("Export Processing Zones", "Give exporters reliable power and simpler rules in special zones.", &[R::Factory(Good::Pharma)]),
        local("Right to Information", "Give citizens a legal right to request government records.", &[R::Group(G::Civic, 5)]),
        local("Civil Service Reform", "Modernise recruitment and procedures in the national administrative service.", &[]),
        local("Rural Work Guarantee", "Offer paid public work to rural households that need it.", &[R::Group(G::Farmers, 5)]),
        local("Diaspora Outreach", "Use embassies to build investment and political links with Indians abroad.", &[]),
        local("Non-Aligned Diplomacy", "Keep good relations with rival powers and work closely with South Africa and Brazil.", &[R::Toward("ZAF", 4), R::Toward("BRA", 4)]),
        local("External Intelligence Agency", "Expand the Research and Analysis Wing's sources and technical staff.", &[]),
        local("High-Altitude Warfare Review", "Apply the lessons of the 1999 Kargil war to mountain troops and supply.", &[]),
        local("Chief of Defence Staff", "Place joint planning for the three services under one senior officer.", &[]),
    ],
    late: super::late::IND,
    own: &[
        focus("ind_1", ECO, "Golden Quadrilateral", "path", 170, "Build modern highways linking Delhi, Mumbai, Chennai and Kolkata.").all(&["growth_compact"])
            .gives(&[R::Tech("container_logistics"), R::Gain(E::Production, 2), R::Factory(Good::Vehicles)]).lean(8),
        focus("ind_2", ECO, "Software Services Exports", "cpu", 140, "Expand software and call-centre services for foreign clients.").all(&["growth_compact"]).not(&["ind_swadeshi"])
            .gives(&[R::Spirit("ind_back_office"), R::Factory(Good::Services), R::Law(S::ManagedTrade)]).lean(12),
        focus("ind_swadeshi", ECO, "Domestic Manufacturing First", "t_shirt", 140, "Protect local textile and steel producers from imports, against business objections.").all(&["growth_compact"]).not(&["ind_2"])
            .gives(&[R::Law(S::SelfReliance), R::Factory(Good::Consumer), R::Factory(Good::Steel), R::Group(G::Labour, 6), R::Group(G::Business, -5)]),
        focus("ind_pharmacy", ECO, "Generic Medicine Exports", "pill", 140, "Supply affordable medicines to poorer countries, despite foreign patent disputes.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Pharma), R::Region("africa", 4), R::Toward("USA", -4), R::Tech("genome_mapping")]).lean(6),
        focus("ind_one_tax", ECO, "National Sales Tax", "receipt", 170, "Replace separate state taxes with one national system to speed internal trade.").any(&["ind_1", "ind_swadeshi"]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::ConsumptionTax), R::Gain(E::Income, 14), R::Gain(E::Administration, 3), R::Group(G::Business, -3)]),
        focus("ind_sun_deserts", ECO, "Desert Solar Power", "leaf", 190, "Build large solar plants in the Thar Desert.").all(&["energy_security"]).needs(&[C::Year(2010)])
            .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 8), R::Law(S::GreenTransition)]),
        focus("ind_make", ECO, "Industrial Expansion", "factory", 200, "Attract electronics and machine production and automate vehicle plants.").any(&["ind_2", "ind_one_tax"]).needs(&[C::Year(2014)])
            .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Machinery), R::Method(Good::Vehicles, PlantMethod::Automated)]),
        focus("ind_schools", SOC, "Girls' Education", "student", 150, "Provide school meals, sanitation and transport so that more girls finish school.").all(&["social_contract"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::PublicMood, 1), R::Gain(E::Research, 2)]).lean(8),
        focus("ind_many_faiths", SOC, "Secular Republic", "users_four", 120, "Defend equal treatment of all faiths, calming tension at home and in the region.").all(&["social_contract"]).not(&["ind_majority"])
            .gives(&[R::Unrest(-7), R::Legitimacy(6), R::Group(G::Faith, -4), R::Region("south_asia", 3)]),
        focus("ind_majority", SOC, "Majority Nationalism", "megaphone", 110, "Mobilise Hindu voters for the governing party, raising unrest and weakening the rule of law.").all(&["social_contract"]).not(&["ind_many_faiths"])
            .gives(&[R::Party(20), R::Group(G::Faith, 10), R::Group(G::Civic, -10), R::Unrest(9), R::Legitimacy(-6), R::Region("south_asia", -4)]).lean(-4),
        focus("ind_identity", SOC, "National Identity Numbers", "fingerprint", 170, "Issue secure identity numbers to widen access to banks and public services.").any(&["ind_schools", "ind_many_faiths", "ind_majority"]).needs(&[C::Year(2009)])
            .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Gain(E::Income, 7)]),
        focus("ind_dividend", SOC, "Youth Employment Plan", "users", 200, "Expand universities and training for the large number of young jobseekers.").any(&["ind_identity", "ind_schools"]).needs(&[C::Year(2012)])
            .gives(&[R::Spirit("ind_youth"), R::Law(S::OpenUniversities)]),
        focus("ind_vaccines", SOC, "Polio Eradication", "first_aid", 150, "Send vaccination teams to every district to end polio transmission.").all(&["ind_schools"])
            .gives(&[R::Tech("universal_vaccination"), R::Project("vaccine_programme"), R::Gain(E::Prestige, 5)]),
        focus("ind_coalition", STA, "Coalition Government", "handshake", 100, "Share power among national and regional parties to secure a majority.").all(&["open_government"]).open(&[C::Elected]).not(&["ind_strong_centre"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Legitimacy(4), R::Wing(Wing::Centre, 6)]).lean(6),
        focus("ind_strong_centre", STA, "Stronger Central Government", "gavel", 120, "Shift powers from the states to Delhi, at the risk of regional protest.").all(&["open_government"]).not(&["ind_coalition"])
            .gives(&[R::Gain(E::Administration, 6), R::Party(8), R::Unrest(4), R::Law(S::Gendarmerie)]),
        focus("ind_midnight_order", STA, "State of Emergency", "siren", 60, "Suspend elections and civil liberties to suppress unrest.").open(&[C::Unelected])
            .gives(&[R::Spirit("ind_emergency"), R::Unrest(-8), R::World(-6)]),
        focus("ind_ballot_returns", STA, "Return to Elections", "scroll", 90, "End emergency rule and hold national elections.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 8), R::World(5)]).lean(18),
        focus("ind_3", WOR, "Look East Policy", "globe", 130, "Expand trade and diplomatic ties with Japan, Myanmar and South-East Asia.").all(&["foreign_service"])
            .gives(&[R::Region("southeast_asia", 5), R::Toward("JPN", 8), R::Offer("JPN", Pact::Trade), R::Toward("MMR", 8)]).lean(8),
        focus("ind_strategic_partner", WOR, "Partnership with Washington", "handshake", 150, "Deepen trade and technology ties with the United States, at some cost with China and Russia.").all(&["foreign_service"]).not(&["ind_old_friend"]).open(&[C::Elected])
            .gives(&[R::Toward("USA", 14), R::Treaty("USA", D::Trade, D::Technology), R::Toward("CHN", -6), R::Toward("RUS", -4)]),
        focus("ind_old_friend", WOR, "Partnership with Moscow", "handshake", 130, "Renew arms, trade and security ties with Russia.").all(&["foreign_service"]).not(&["ind_strategic_partner"])
            .gives(&[R::Offer("RUS", Pact::Alliance), R::Treaty("RUS", D::Trade, D::Arms), R::Toward("USA", -4)]),
        focus("ind_bus", WOR, "Kashmir Bus Service", "steering_wheel", 150, "Open a bus route across the line of control to support talks with Pakistan.").all(&["summit_circuit"]).not(&["ind_hard_line"])
            .gives(&[R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -14), R::Foothold("PAK", 8), R::Letter("ind_attack", 700)]).lean(4),
        focus("ind_hard_line", WOR, "Hard Line on Kashmir", "barricade", 110, "Suspend talks and strengthen border forces, raising tension in the valley.").all(&["force_review"]).not(&["ind_bus"])
            .gives(&[R::Heat(F::Kashmir, 12), R::Gain(E::Readiness, 12), R::Group(G::Security, 6), R::Party(8), R::Infamy(4)]),
        focus("ind_neighbourhood", WOR, "Neighbourhood First", "house", 150, "Offer development aid and infrastructure to Bangladesh, Nepal and other neighbours.").any(&["ind_bus", "ind_3"])
            .gives(&[R::Region("south_asia", 7), R::Foothold("BGD", 10), R::Foothold("NPL", 10)]),
        mission("ind_ocean", WOR, "Indian Ocean Leadership", "waves", "Hold three South Asian states in the sphere.").all(&["ind_neighbourhood"])
            .needs(&[C::Region("south_asia", 3)]).gives(&[R::Gain(E::Navy, 6), R::Gain(E::InfluenceGain, 5)]),
        mission("ind_valley", WOR, "Calm in Kashmir", "mountains", "See the Kashmir dispute cool below thirty, or settled.").all(&["ind_bus"])
            .needs(&[C::Quiet(F::Kashmir, 30)]).gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 8), R::Gain(E::Procurement, 4)]),
        focus("ind_voice_south", WOR, "Voice of the Global South", "megaphone", 200, "Represent developing countries in international negotiations.").any(&["ind_pharmacy", "ind_old_friend", "ind_strategic_partner"]).needs(&[C::Year(2018)])
            .gives(&[R::Gain(E::EnvoySlots, 1), R::World(4), R::Region("africa", 4)]),
        focus("ind_restraint", ARM, "Minimum Deterrence", "scales", 110, "Keep a small nuclear force and a pledge not to use it first.").all(&["force_review"]).not(&["ind_open_test"])
            .gives(&[R::Heat(F::Kashmir, -6), R::Toward("USA", 6), R::Toward("JPN", 6), R::Gain(E::Prestige, 3)]).lean(5),
        focus("ind_open_test", ARM, "Further Nuclear Tests", "warning", 120, "Test new weapons to strengthen deterrence, provoking Pakistan and foreign governments.").all(&["force_review"]).not(&["ind_restraint"])
            .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Combat, 3), R::Heat(F::Kashmir, 10), R::Toward("USA", -10), R::Toward("JPN", -12), R::Infamy(5)]),
        focus("ind_carrier", ARM, "Aircraft Carrier Programme", "anchor", 190, "Build an aircraft carrier in Kochi and expand the escort fleet.").any(&["joint_command", "ind_restraint"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("missile_ships")]),
        focus("ind_mountain_corps", ARM, "Mountain Corps", "mountains", 150, "Raise specialised troops and build roads for the Himalayan border.").all(&["joint_command"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 6), R::Commander, R::Toward("CHN", -4)]),
        focus("ind_moon", ARM, "Lunar Probe", "rocket_launch", 200, "Send a low-cost scientific probe to the Moon.").any(&["ind_carrier", "ind_mountain_corps", "ind_make"]).needs(&[C::Year(2008)])
            .gives(&[R::Tech("satellite_navigation"), R::Gain(E::Prestige, 7), R::Gain(E::Research, 3)]).lean(6),
    ],
    spirits: &[
        spirit("ind_permit", "Licence and Permit Rules", "file_text", "Complex licences delay investment and production.", &[(E::Income, -6), (E::Production, -1)], End::Years(6)).opening(),
        spirit("ind_back_office", "Outsourced Services Boom", "device_mobile", "Foreign firms are moving software and support work to Indian cities.", &[(E::Income, 12), (E::Research, 2)], End::Years(15)),
        spirit("ind_youth", "Young Workforce", "users", "A growing number of trained young workers supports production.", &[(E::Production, 3), (E::PublicMood, 1)], End::Years(12)),
        spirit("ind_emergency", "State of Emergency", "siren", "Censorship and detention suppress opposition and public debate.", &[(E::Covert, 10), (E::PublicMood, -2)], End::Rule),
    ],
    letters: &[
        letter("ind_attack", "Attack on a City Station", "Gunmen have attacked a crowded railway station, and evidence points across the border.", &[
            ("Share the evidence, keep talking", &[R::Talks(F::Kashmir, 6), R::Party(-10), R::Gain(E::Prestige, 5)]),
            ("Suspend the talks", &[R::Heat(F::Kashmir, 14), R::Party(10), R::Gain(E::Readiness, 8)]),
        ]),
    ],
};
