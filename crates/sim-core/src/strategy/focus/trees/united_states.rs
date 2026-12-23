//! United States. Background: the largest economy, a budget in surplus after a long boom,
//! an overheated technology market, unmatched reach abroad and a sharply divided electorate.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "USA",
    motto: "The loudest voice in every room",
    limbs: ["The Engine", "Main Street", "The Capitol", "The Free World", "The Pentagon"],
    trunk: [
        local("What to Do with a Surplus", "For once there is money left over. Everyone has a plan for it.", &[]),
        local("Fuel for the Highway", "Eight cylinders, two hundred million cars and one worried energy secretary.", &[]),
        local("The Breadbasket Bill", "Corn, soy and several hundred pages of small print.", &[R::Group(G::Farmers, 6)]),
        local("Made for Export", "Aircraft, films, software. The trade office learns to say please.", &[R::Factory(Good::Electronics)]),
        local("Sunshine Rules", "Meetings in public, minutes online, lobbyists in the corridor.", &[]),
        local("Reinventing Government", "Fourteen agencies regulate pizza. Start there.", &[]),
        local("The Kitchen Table", "Wages, school fees, the doctor's bill. Win here and you win.", &[R::Group(G::Labour, 4)]),
        local("The Long Telegram", "More posts, more languages, fewer surprises.", &[]),
        local("Shuttle Diplomacy", "The secretary's plane has its own weather.", &[R::Talks(F::Levant, 8)]),
        local("The Big Ear", "Every signal, everywhere. Sorting them is the hard part.", &[R::Service(B::Analysis, 5)]),
        local("The Quadrennial Review", "A thousand pages on what the next war will not look like.", &[]),
        local("Jointness", "The Navy borrows an Army radio. It works.", &[R::Commander]),
    ],
    late: super::late::USA,
    own: &[
        focus("usa_1", ECO, "Digital Frontier", "cpu", 120, "Wire every school and let the garages do the rest.").all(&["growth_compact"])
            .gives(&[R::Spirit("usa_new_economy"), R::Tech("broadband_networks")]).lean(12),
        focus("usa_tax_cut", ECO, "It Is Your Money", "receipt", 90, "Send the surplus home in envelopes.").all(&["growth_compact"]).not(&["usa_lockbox"])
            .gives(&[R::Law(S::FlatTax), R::Gain(E::Approval, 4), R::Group(G::Business, 8), R::Group(G::Labour, -4)]),
        focus("usa_lockbox", ECO, "The Lockbox", "vault", 110, "Pay down the debt while the sun shines. Nobody throws a parade for it.").all(&["growth_compact"]).not(&["usa_tax_cut"])
            .gives(&[R::Law(S::ProgressiveTax), R::Gain(E::Income, 12), R::Gain(E::Approval, -1)]).lean(4),
        focus("usa_shale", ECO, "Under the Prairie", "gas_pump", 180, "Drill down, then sideways, then argue about the water.").all(&["energy_security"]).not(&["usa_green_jobs"]).needs(&[C::Year(2005)])
            .gives(&[R::Tech("tight_rock_drilling"), R::Factory(Good::Gas), R::Factory(Good::Oil), R::Law(S::ExtractFirst)]),
        focus("usa_green_jobs", ECO, "Green Jobs", "leaf", 170, "Turbines in Iowa, batteries in Nevada, votes in Michigan.").all(&["energy_security"]).not(&["usa_shale"]).needs(&[C::Year(2005)])
            .gives(&[R::Law(S::GreenTransition), R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 5), R::Group(G::Civic, 6)]),
        mission("usa_oil_seller", ECO, "Independence Day", "fire", "Sell more oil abroad than the country buys.").any(&["usa_shale", "usa_green_jobs"])
            .needs(&[C::Any(&[C::Exports(Good::Oil), C::Exports(Good::Gas)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 6)]),
        focus("usa_wall_street", ECO, "Clean Up Wall Street", "gavel", 150, "Someone has to read the footnotes.").any(&["usa_tax_cut", "usa_lockbox"]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::SocialMarket), R::Spirit("usa_rules"), R::Group(G::Business, -7)]),
        focus("usa_moonshot", ECO, "Back to the Moon", "rocket_launch", 220, "This time to stay, says the banner. The banner is reused.").all(&["usa_1"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("reusable_rockets"), R::Project("space_station"), R::Gain(E::Prestige, 6)]),
        focus("usa_thinking_machines", ECO, "Thinking Machines", "robot", 210, "The new factories hum, think and ask for more electricity.").all(&["usa_1"]).needs(&[C::Year(2016)])
            .gives(&[R::Tech("machine_learning"), R::Method(Good::Electronics, PlantMethod::Automated), R::Gain(E::Research, 4)]),
        focus("usa_health", SOC, "A Doctor for Everyone", "first_aid", 180, "Forty million people have no cover. Several thousand lobbyists have views.").all(&["social_contract"]).not(&["usa_own_feet"])
            .open(&[C::Elected]).gives(&[R::Law(S::SocialInsurance), R::Gain(E::PublicMood, 2), R::Group(G::Business, -6), R::Gain(E::Cash, -30)]),
        focus("usa_own_feet", SOC, "Stand on Your Own Feet", "user", 120, "Smaller cheques, stricter rules, thicker rulebook.").all(&["social_contract"]).not(&["usa_health"])
            .gives(&[R::Law(S::WorkTested), R::Gain(E::Income, 10), R::Group(G::Faith, 5), R::Unrest(3)]),
        focus("usa_borderland", SOC, "The Long Border", "barricade", 130, "A fence, a gate, or both. Everyone wants a photograph there.").all(&["social_contract"]).not(&["usa_dream"])
            .gives(&[R::Law(S::ClosedBorders), R::Group(G::Security, 6), R::Region("latin_america", -3), R::Party(8)]),
        focus("usa_dream", SOC, "A Path to Citizenship", "key", 140, "Eleven million people step out of the shadows and into a queue.").all(&["social_contract"]).not(&["usa_borderland"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 8), R::Region("latin_america", 4), R::Group(G::Faith, -5)]),
        focus("usa_schools", SOC, "No School Left Behind", "graduation", 130, "Tests in every spring. The children were not consulted.").any(&["usa_health", "usa_own_feet"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Tech("open_universities")]),
        focus("usa_heal", SOC, "One Nation Again", "handshake", 200, "Town halls, slow television and a truce at Thanksgiving.").any(&["usa_dream", "usa_borderland"]).needs(&[C::Year(2016)])
            .open(&[C::Elected]).gives(&[R::Spirit("usa_truce"), R::Unrest(-8), R::Legitimacy(6)]),
        focus("usa_campaign_money", STA, "Money out of Politics", "hand_coins", 140, "Every senator supports it, in principle, next year.").all(&["open_government"])
            .open(&[C::Elected]).gives(&[R::Legitimacy(8), R::Law(S::OpenRecords), R::Group(G::Business, -4)]).lean(-4),
        focus("usa_homeland", STA, "Homeland Office", "shield_star", 110, "Twenty-two agencies move into one building and argue about parking.").all(&["civil_service"]).not(&["usa_liberties"])
            .gives(&[R::Law(S::Gendarmerie), R::Service(B::CounterIntelligence, 12), R::Group(G::Civic, -7), R::Group(G::Security, 7)]),
        focus("usa_liberties", STA, "The Fourth Amendment", "scales", 110, "Get a warrant. Yes, for that too.").all(&["civil_service"]).not(&["usa_homeland"])
            .open(&[C::Elected]).gives(&[R::Law(S::CommunityPolicing), R::Group(G::Civic, 8), R::Legitimacy(5), R::Service(B::Signals, -5)]),
        focus("usa_emergency", STA, "The Permanent Emergency", "siren", 60, "It was meant to last thirty days. The posters are being reprinted.").open(&[C::Unelected])
            .gives(&[R::Spirit("usa_command"), R::Law(S::SecretPolice), R::World(-6)]),
        focus("usa_restore", STA, "We the People", "scroll", 100, "Read the old parchment aloud, on every channel, at eight.").all(&["usa_emergency"]).open(&[C::Unelected])
            .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Approval, 8), R::World(5)]).lean(14),
        focus("usa_2", WOR, "Indispensable Nation", "globe", 130, "If something happens, someone calls. Usually here.").all(&["foreign_service"]).not(&["usa_come_home"])
            .gives(&[R::Gain(E::InfluenceGain, 6), R::Cohesion(6), R::Spirit("usa_world_order")]).lean(14),
        focus("usa_come_home", WOR, "Come Home, America", "house", 120, "Fewer bases, fewer funerals, fewer invitations.").all(&["foreign_service"]).not(&["usa_2"])
            .gives(&[R::Spirit("usa_fortress"), R::Cohesion(-10), R::Gain(E::Approval, 5), R::Gain(E::Procurement, 8)]),
        focus("usa_pacific", WOR, "Pivot to the Pacific", "waves", 150, "Turn the big map round. Yes, that ocean.").all(&["usa_2"]).not(&["usa_engage"])
            .gives(&[R::Heat(F::Taiwan, 6), R::Region("southeast_asia", 4), R::Toward("JPN", 8), R::Toward("CHN", -10), R::Treaty("JPN", D::Technology, D::Basing)]),
        focus("usa_engage", WOR, "Engagement with Beijing", "handshake", 140, "Trade first, sermons second, ping-pong optional.").any(&["usa_2", "usa_come_home"]).not(&["usa_pacific"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Heat(F::Taiwan, -10), R::Group(G::Labour, -5), R::Factory(Good::Consumer)]),
        focus("usa_holy_land", WOR, "Two Tents at the Lake", "peace", 160, "Lock the delegations in with bad coffee and one map.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Levant, 22), R::Heat(F::Levant, -12), R::Gain(E::Prestige, 4)]),
        focus("usa_havana", WOR, "Ninety Miles", "sailboat", 130, "Half a century of not speaking is a long time for neighbours.").any(&["usa_engage", "usa_come_home", "usa_holy_land"])
            .gives(&[R::Toward("CUB", 16), R::Embassy("CUB"), R::Letter("usa_exiles", 200)]),
        mission("usa_hemisphere", WOR, "Good Neighbours", "map", "Hold four Latin American states in the sphere.").all(&["summit_circuit"])
            .needs(&[C::Region("latin_america", 4)]).gives(&[R::Gain(E::Income, 6), R::Heat(F::Andes, -8), R::Gain(E::EnvoyEffect, 6)]),
        mission("usa_seven_friends", WOR, "Arsenal of Friends", "shield_star", "Stand in alliance with five powers.").all(&["usa_2"])
            .needs(&[C::Allies(5)]).gives(&[R::Gain(E::Combat, 3), R::Gain(E::Influence, 40)]),
        focus("usa_3", ARM, "Full Spectrum Dominance", "airplane", 180, "Land, sea, air, space and the evening news.").all(&["joint_command"]).not(&["usa_dividend"])
            .gives(&[R::Gain(E::Combat, 5), R::Tech("networked_command"), R::Infamy(2)]).lean(6),
        focus("usa_dividend", ARM, "The Peace Dividend", "dove", 120, "Close the bases nobody can find on a map.").all(&["force_review"]).not(&["usa_3"]).needs(&[C::TensionBelow(45)])
            .gives(&[R::Gain(E::Procurement, 10), R::Gain(E::Army, -6), R::Gain(E::Tension, -2), R::Group(G::Security, -7)]),
        focus("usa_shield", ARM, "The Roof over America", "shield_chevron", 200, "Hit a bullet with a bullet, says the brochure.").all(&["force_review"]).needs(&[C::Year(2003)])
            .gives(&[R::Tech("missile_defence"), R::Project("missile_shield"), R::Toward("RUS", -8), R::Toward("CHN", -5)]),
        focus("usa_drones", ARM, "Pilots in Nevada", "drone", 170, "The crew goes home for dinner. The questions stay.").any(&["usa_3", "usa_shield"]).needs(&[C::Year(2004)])
            .gives(&[R::Tech("unmanned_aircraft"), R::Gain(E::Air, 8), R::Infamy(3)]),
        focus("usa_next_century", ARM, "An Alliance for the Century", "strategy", 220, "Old friends, new threats and a much longer seating plan.").any(&["usa_seven_friends", "usa_drones"]).needs(&[C::Year(2020)])
            .gives(&[R::Gain(E::EnvoySlots, 1), R::Cohesion(10), R::Doctrine(Doctrine::Firepower)]),
    ],
    spirits: &[
        spirit("usa_bubble", "Irrational Exuberance", "chart_line_up", "A company with no product is worth more than an airline.", &[(E::Income, 8)], End::Years(2)).opening(),
        spirit("usa_new_economy", "The New Economy", "cpu", "Two people, one garage, forty billion dollars.", &[(E::Research, 5), (E::Income, 6)], End::Years(12)),
        spirit("usa_rules", "Rules for the Casino", "gavel", "The bankers call it the end of the world. It is a form.", &[(E::PublicMood, 1), (E::Income, 5)], End::Years(12)),
        spirit("usa_truce", "The Thanksgiving Truce", "handshake", "Nobody mentions it. That is the whole idea.", &[(E::PublicMood, 1), (E::InfluenceGain, 4)], End::Years(8)),
        spirit("usa_command", "Government by Decree", "siren", "The republic is resting.", &[(E::Covert, 15), (E::PublicMood, -2)], End::Rule),
        spirit("usa_world_order", "The Rules-Based Order", "globe", "You wrote most of the rules.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 4)], End::While(C::InfamyBelow(45))),
        spirit("usa_fortress", "Fortress America", "castle_turret", "Two oceans and a locked door.", &[(E::Covert, 10), (E::Income, 10), (E::InfluenceGain, -5)], End::Years(12)),
    ],
    letters: &[
        letter("usa_exiles", "A Rally in Miami", "Families who fled the island fill a boulevard. Others in the crowd hold plane tickets.", &[
            ("Keep talking to Havana", &[R::Offer("CUB", Pact::Trade), R::Party(-8)]),
            ("Slow down", &[R::Toward("CUB", -8), R::Party(8)]),
        ]),
    ],
};
