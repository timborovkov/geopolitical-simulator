//! United Kingdom. Background: a large finance and services economy, old industrial towns
//! in decline, new devolved assemblies, North Sea output near its peak, and an old habit
//! of standing between Europe and America.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "GBR",
    motto: "Between Europe, the Atlantic, and renewal at home",
    limbs: ["City and Industry", "Towns and Services", "Westminster", "Europe and the Ocean", "The Forces"],
    trunk: [
        local("Binding Budget Rules", "Anchor fiscal credibility with binding borrowing rules before expanding long-term commitments.", &[]),
        local("Replacement for North Sea Gas", "Prepare alternative energy supply chains while North Sea oil and gas revenues remain strong.", &[]),
        local("Food Safety Reform", "Tighten biosecurity, modernise rural supply chains, and rebuild confidence in British agriculture.", &[R::Group(G::Farmers, 6)]),
        local("Financial Services Exports", "Promote financial services, legal arbitration, and creative exports across global markets.", &[R::Factory(Good::Services)]),
        local("Freedom of Information", "Enshrine public access to government records to strengthen institutional accountability.", &[R::Group(G::Civic, 4)]),
        local("A Delivery Unit", "Establish a central cabinet performance office to track departmental targets and public outcomes.", &[]),
        local("Youth Employment Programme", "Guarantee subsidised employment, apprenticeships, or training for young jobseekers.", &[R::Group(G::Labour, 4)]),
        local("Diplomatic Expansion", "Open new embassies and trade missions across emerging economic regions.", &[]),
        local("Commonwealth Summit", "Leverage Commonwealth ties to deepen trade, diplomatic alignment, and development partnerships.", &[R::Region("africa", 2)]),
        local("Signals Modernisation", "Upgrade GCHQ cryptanalysis, satellite interception, and technical intelligence capabilities.", &[]),
        local("Strategic Defence Review", "Shift the armed forces toward rapid-reaction expeditionary brigades and joint procurement.", &[]),
        local("Permanent Joint Headquarters", "Unify army, navy, and air force operational planning under a single joint command.", &[]),
    ],
    late: super::late::GBR,
    own: &[
        // City and industry
        focus("gbr_1", ECO, "Third Way", "scales", 100, "Pair market-driven growth with targeted public investment in schools, health, and infrastructure.").all(&["growth_compact"])
            .open(&[C::Elected]).gives(&[R::Spirit("gbr_third_way"), R::Wing(Wing::Centre, 6)]).lean(12),
        focus("gbr_light_touch", ECO, "Light-Touch Regulation", "trend_up", 130, "Streamline financial oversight to attract global banking capital, accepting greater systemic risk.").all(&["gbr_1"]).not(&["gbr_works"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("gbr_big_bang"), R::Group(G::Business, 8), R::Letter("gbr_bank", 1100)]).lean(8),
        focus("gbr_works", ECO, "Industrial Renewal", "wrench", 150, "Channel capital and industrial policy into revitalising Britain's regional manufacturing base.").any(&["gbr_1", "gbr_martial"]).not(&["gbr_light_touch"])
            .gives(&[R::Law(S::SocialMarket), R::Factory(Good::Machinery), R::Factory(Good::Vehicles), R::EndSpirit("gbr_towns"), R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        focus("gbr_offshore_wind", ECO, "North Sea Wind", "wind", 160, "Develop utility-scale offshore wind arrays across the shallow banks of the North Sea.").all(&["energy_security"])
            .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir)]),
        focus("gbr_science", ECO, "Science Corridors", "atom", 140, "Link research universities, biotech clusters, and venture capital into dedicated innovation zones.").any(&["export_offensive", "gbr_works"])
            .gives(&[R::Gain(E::Research, 4), R::Project("science_city")]),
        mission("gbr_drugs", ECO, "Pharmaceutical Export Hub", "pill", "Achieve a net export surplus in pharmaceuticals.").all(&["gbr_science"])
            .needs(&[C::Exports(Good::Pharma), C::Industry(Good::Pharma, 8)]).gives(&[R::Gain(E::Income, 6), R::Tech("targeted_therapies"), R::Gain(E::Prestige, 3)]),
        focus("gbr_after_crash", ECO, "Ring-Fence the Banks", "bank", 180, "Separate retail banking from investment risk, raise capital reserves, and curb speculative bonuses.").all(&["gbr_light_touch"]).needs(&[C::PriceCrash])
            .gives(&[R::EndSpirit("gbr_big_bang"), R::Gain(E::Income, 8), R::Group(G::Business, -6), R::Gain(E::Approval, 4)]),
        focus("gbr_northern", ECO, "Northern Rail Corridor", "train", 200, "Build high-capacity rail links connecting northern industrial cities to London and major ports.").any(&["gbr_works", "gbr_science"]).needs(&[C::Finished(13), C::DebtBelow(110)])
            .gives(&[R::Project("rail_network"), R::Gain(E::Production, 2), R::EndSpirit("gbr_towns"), R::Unrest(-4)]),
        // Towns and services
        focus("gbr_2", SOC, "Creative Industries Plan", "music", 75, "Back British music, film, broadcasting, and design as flagship cultural exports.").all(&["social_contract"])
            .gives(&[R::World(3), R::Gain(E::Prestige, 3), R::Factory(Good::Services)]),
        focus("gbr_hospitals", SOC, "NHS Modernisation", "first_aid", 160, "Expand hospital capacity, recruit medical staff, and cut waiting times across the health service.").all(&["social_contract"])
            .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 6), R::Gain(E::Cash, -25)]),
        focus("gbr_melting_pot", SOC, "Open Labour Market", "door_open", 110, "Open skilled and service labour migration to fill workforce shortages and drive urban growth.").all(&["gbr_2"]).not(&["gbr_borders"])
            .gives(&[R::Law(S::OpenDoor), R::Spirit("gbr_newcomers"), R::Group(G::Faith, -5)]).lean(4),
        focus("gbr_borders", SOC, "Points-Based Immigration", "barricade", 110, "Introduce strict points-based entry controls prioritising high-skill visas and tighter border enforcement.").all(&["gbr_2"]).not(&["gbr_melting_pot"])
            .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Labour, 4), R::Group(G::Business, -4)]),
        focus("gbr_good_friday", SOC, "Power-Sharing Settlement", "peace", 120, "Consolidate peace in Northern Ireland through decommissioning, policing reform, and devolved governance.").all(&["civil_service"])
            .open(&[C::Elected]).gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Gain(E::Prestige, 4), R::Foothold("IRL", 12)]).lean(10),
        focus("gbr_long_lives", SOC, "Ageing Society Plan", "heart", 190, "Reform pensions, social care, and digital healthcare to meet the demands of an older population.").any(&["gbr_hospitals", "gbr_melting_pot"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("telemedicine"), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5)]),
        // Westminster
        focus("gbr_devolution", STA, "Devolved Assemblies", "map", 120, "Transfer fiscal and legislative authority to Scotland, Wales, and regional institutions.").all(&["open_government"]).not(&["gbr_strong_centre"])
            .open(&[C::Elected]).gives(&[R::Legitimacy(6), R::Unrest(-4), R::Wing(Wing::Reform, 5), R::Letter("gbr_vote", 2200)]).lean(10),
        focus("gbr_strong_centre", STA, "Parliamentary Supremacy", "gavel", 110, "Reassert Westminster's legislative authority over regional bodies to preserve uniform national policy.").all(&["open_government"]).not(&["gbr_devolution"])
            .gives(&[R::Gain(E::Administration, 5), R::Unrest(5), R::Wing(Wing::OldGuard, 6)]),
        focus("gbr_fair_votes", STA, "Electoral Reform", "scales", 150, "Replace first-past-the-post with proportional representation to align seats with the national vote.").all(&["gbr_devolution"])
            .open(&[C::Elected]).gives(&[R::Law(S::ProportionalBallot), R::Legitimacy(6)]).lean(-12),
        focus("gbr_martial", STA, "Emergency Powers Act", "siren", 60, "Suspend normal parliamentary oversight and centralise security powers under executive decree.").open(&[C::Unelected])
            .gives(&[R::Law(S::NationalPolice), R::Unrest(-8), R::World(-4), R::Loyalty(8)]),
        focus("gbr_council", STA, "Council of the Realm", "crown", 120, "Replace elected cabinet accountability with an appointed council of peers, commanders, and senior officials.").all(&["gbr_martial"]).open(&[C::Unelected])
            .gives(&[R::Spirit("gbr_realm"), R::Succession(15), R::Group(G::Civic, -8)]),
        focus("gbr_restoration", STA, "Restore Parliament", "door_open", 100, "Lift emergency rule, reconvene the House of Commons, and schedule free general elections.").all(&["gbr_martial"]).open(&[C::Unelected]).not(&["gbr_council"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 6), R::World(4)]).lean(12),
        // Europe and the ocean
        focus("gbr_3", WOR, "Transatlantic Bridge", "handshake", 110, "Position London as the indispensable diplomatic link between Washington and European capitals.").all(&["foreign_service"]).not(&["gbr_alone"])
            .gives(&[R::Toward("USA", 8), R::Toward("FRA", 6), R::Toward("DEU", 6), R::Cohesion(5)]).lean(12),
        focus("gbr_heart_europe", WOR, "Closer European Integration", "flag", 150, "Deepen integration with European institutions to shape single-market rules from the inside.").all(&["gbr_3"]).not(&["gbr_ocean"])
            .open(&[C::Org(OrgField::Economic)]).gives(&[R::Spirit("gbr_single_market"), R::Cohesion(8), R::Law(S::OpenTrade), R::Letter("gbr_referendum", 3000)]),
        focus("gbr_ocean", WOR, "The Special Relationship", "handshake", 150, "Prioritise strategic intelligence, defence technology, and diplomatic alignment with the United States.").all(&["gbr_3"]).not(&["gbr_heart_europe"])
            .open(&[C::Ally("USA")]).gives(&[R::Treaty("USA", D::Intelligence, D::Technology), R::Toward("FRA", -6), R::Service(B::Signals, 10)]).lean(4),
        focus("gbr_alone", WOR, "Global Britain", "sailboat", 140, "Pursue an independent trade and maritime grand strategy outside continental political blocs.").any(&["gbr_strong_centre", "gbr_council"]).not(&["gbr_3"])
            .gives(&[R::Spirit("gbr_island"), R::Law(S::ManagedTrade), R::Toward("DEU", -8), R::Toward("FRA", -8)]),
        focus("gbr_commonwealth", WOR, "Commonwealth Trade Network", "globe", 140, "Convert historical Commonwealth links into modern bilateral trade and investment agreements.").all(&["summit_circuit"])
            .gives(&[R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Region("south_asia", 3)]),
        mission("gbr_family", WOR, "Global Trade Web", "users_three", "Hold trade agreements with five powers simultaneously.").all(&["gbr_commonwealth"])
            .needs(&[C::TradePartners(5)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::Influence, 30)]),
        focus("gbr_debt_relief", WOR, "Multilateral Debt Relief", "hand_heart", 120, "Lead international debt cancellation and development aid initiatives across sub-Saharan Africa.").any(&["summit_circuit", "gbr_2"])
            .gives(&[R::Region("africa", 5), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -20)]).lean(5),
        mission("gbr_aid_circle", WOR, "African Partnerships", "map_pin", "Bring three African states into your sphere of influence.").all(&["gbr_debt_relief"])
            .needs(&[C::Region("africa", 3)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Gain(E::Prestige, 5)]),
        focus("gbr_new_deal", WOR, "Strategic Settlement", "compass", 220, "Codify a durable post-Cold War foreign policy consensus backed by expanded diplomatic reach.").any(&["gbr_heart_europe", "gbr_ocean", "gbr_alone"]).needs(&[C::Finished(23)])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::EnvoySlots, 1), R::World(4)]),
        // Forces
        focus("gbr_carriers", ARM, "Carrier Strike Programme", "anchor", 200, "Commission two fleet aircraft carriers to restore blue-water naval power projection.").all(&["force_review"]).not(&["gbr_peacekeepers"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("carrier_groups"), R::Gain(E::Procurement, -3)]),
        focus("gbr_peacekeepers", ARM, "Stabilisation Forces", "dove", 120, "Focus defence doctrine on peacekeeping, reconstruction, and rapid humanitarian intervention.").all(&["force_review"]).not(&["gbr_carriers"])
            .gives(&[R::Talks(F::Balkans, 12), R::Heat(F::Balkans, -12), R::Gain(E::Procurement, 5), R::Gain(E::Prestige, 3)]).lean(4),
        focus("gbr_quiet_service", ARM, "Cyber Security Command", "fingerprint", 140, "Integrate intelligence agencies and military cyber units to protect critical national networks.").all(&["listening_posts"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::Tech("cyber_defence"), R::Commander]),
        focus("gbr_deep_boats", ARM, "Continuous At-Sea Deterrent", "waves", 210, "Modernise the nuclear submarine fleet to guarantee uninterrupted strategic deterrence.").any(&["gbr_carriers", "gbr_quiet_service"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Firepower)]),
    ],
    spirits: &[
        spirit("gbr_towns", "Post-Industrial Decline", "house", "Former mining and manufacturing towns continue to suffer chronic underinvestment.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("gbr_third_way", "The Third Way", "scales", "Market competitiveness balanced with sustained public-service investment.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(8)),
        spirit("gbr_big_bang", "Global Financial Hub", "chart_line_up", "London attracts vast international capital flows alongside growing inequality.", &[(E::Income, 16), (E::PublicMood, -1)], End::Years(12)),
        spirit("gbr_newcomers", "Cosmopolitan Workforce", "globe", "High-skill and service migration energises research and metropolitan growth.", &[(E::Research, 3), (E::Income, 6)], End::Years(15)),
        spirit("gbr_realm", "Order of the Realm", "crown", "Centralised executive control suppresses dissent at the expense of civil liberties.", &[(E::Covert, 10), (E::PublicMood, -1)], End::Rule),
        spirit("gbr_single_market", "Single Market Champion", "package", "Frictionless European trade boosts exports and diplomatic leverage in Brussels.", &[(E::Income, 12), (E::InfluenceGain, 3)], End::While(C::Org(OrgField::Economic))),
        spirit("gbr_island", "Maritime Independence", "sailboat", "Sovereign trade and defence policy outside continental alignments.", &[(E::Covert, 8), (E::Combat, 3), (E::Income, -6)], End::Years(12)),
    ],
    letters: &[
        letter("gbr_bank", "High-Street Bank Run", "Depositors are queuing outside a major retail bank facing a liquidity freeze. The Chancellor requests an immediate decision before markets reopen.", &[
            ("Guarantee every deposit", &[R::Gain(E::Cash, -50), R::Gain(E::Approval, 3), R::EndSpirit("gbr_big_bang")]),
            ("Let the bank fail", &[R::Gain(E::Approval, -6), R::Group(G::Business, -8), R::Unrest(5)]),
        ]),
        letter("gbr_vote", "Scottish Independence Demand", "The devolved parliament in Edinburgh is demanding a binding referendum on leaving the United Kingdom.", &[
            ("Offer expanded devolution instead", &[R::Gain(E::Administration, -3), R::Unrest(-3), R::Gain(E::Cash, -10)]),
            ("Authorise the referendum", &[R::Legitimacy(8), R::Unrest(6), R::Gain(E::Prestige, -2)]),
        ]),
        letter("gbr_referendum", "Backbench European Revolt", "Eurosceptic MPs are threatening a parliamentary rebellion unless you commit to an in-or-out referendum on European membership.", &[
            ("Refuse and enforce party discipline", &[R::Party(-20), R::Gain(E::Influence, -15)]),
            ("Promise treaty renegotiation", &[R::Cohesion(-6), R::Party(10), R::Wing(Wing::OldGuard, 5)]),
        ]),
    ],
};
