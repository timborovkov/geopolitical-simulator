//! Cuba. Background: a one-party state ten years after losing its main trade partner,
//! under a long United States embargo, with excellent doctors and schools, old machines,
//! sugar in decline and tourism rising.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CUB",
    motto: "One-party rule under a long embargo",
    limbs: ["Economy", "Health and Society", "The Revolution", "Foreign Policy", "The Armed Forces"],
    trunk: [
        local("Economic Recovery Plan", "Restore transport and production after the shortages of the 1990s.", &[]),
        local("Power Cut Reduction", "Repair old power stations and reduce daily blackouts.", &[]),
        local("Urban Farms", "Expand city gardens and irrigation to supply fresh food.", &[R::Tech("drip_irrigation")]),
        local("Nickel and Cigar Exports", "Increase sales of nickel, cigars and rum outside the embargo.", &[R::Factory(Good::Metals)]),
        local("Neighbourhood Meetings", "Collect complaints and proposals through regular local meetings.", &[]),
        local("Simpler Administration", "Combine offices and remove unnecessary permits.", &[]),
        local("Food Ration Guarantee", "Protect the basic food ration for every household.", &[]),
        local("Embassy Network", "Keep wide diplomatic representation despite limited resources.", &[]),
        local("Non-Aligned Cooperation", "Strengthen links with African and other non-aligned governments.", &[R::Region("africa", 2)]),
        local("Human Intelligence Abroad", "Expand networks of agents in foreign cities.", &[R::Service(B::HumanSources, 8)]),
        local("Military Equipment Review", "Keep older Soviet vehicles working and retire those beyond repair.", &[]),
        local("Civil Defence Doctrine", "Prepare local militias and tunnels for defence against invasion.", &[]),
    ],
    late: super::late::CUB,
    own: &[
        focus("cub_2", ECO, "Special Period Recovery", "grains", 140, "Restore farm production and end the severest shortages.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("cub_special_period"), R::Factory(Good::Grain), R::Gain(E::FoodCapacity, 4)]).lean(16),
        focus("cub_tourists", ECO, "Tourism Expansion", "suitcase", 130, "Build hotels to earn foreign currency, though tourist jobs widen income gaps.").all(&["growth_compact"])
            .gives(&[R::Factory(Good::Services), R::Factory(Good::Services), R::Spirit("cub_two_moneys"), R::Group(G::Civic, -2)]).lean(6),
        focus("cub_own_account", ECO, "Legal Small Businesses", "storefront", 150, "License more private workshops and restaurants, over conservative objections.").any(&["cub_2", "cub_tourists"]).not(&["cub_battle"])
            .gives(&[R::Law(S::GuidedMarket), R::Gain(E::Income, 12), R::Wing(Wing::Reform, 7), R::Loyalty(-4)]),
        focus("cub_battle", ECO, "Socialist Recentralisation", "megaphone", 120, "Close private businesses and return services to state control.").any(&["cub_2", "cub_tourists"]).not(&["cub_own_account"])
            .gives(&[R::Law(S::CommandEconomy), R::Law(S::SelfReliance), R::Loyalty(8), R::Wing(Wing::OldGuard, 7), R::Gain(E::PublicMood, 1)]),
        focus("cub_vaccine_lab", ECO, "Vaccine Research", "flask", 160, "Expand biotechnology laboratories and exports of medicine.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Pharma), R::Tech("genome_mapping"), R::Gain(E::Research, 4)]).lean(10),
        focus("cub_sugar_end", ECO, "Sugar Mill Closures", "factory", 130, "Close unprofitable mills and retrain workers, at a cost to rural towns.").any(&["cub_own_account", "cub_battle"])
            .gives(&[R::Gain(E::Income, 9), R::Unrest(4), R::Group(G::Farmers, -6), R::Law(S::OpenUniversities)]),
        focus("cub_one_currency", ECO, "Currency Unification", "coins", 170, "End the separate currencies that divide wages from imported goods.").all(&["cub_tourists"]).needs(&[C::Year(2008)])
            .gives(&[R::EndSpirit("cub_two_moneys"), R::Gain(E::Income, 8), R::Gain(E::Approval, -4), R::Gain(E::Administration, 3)]),
        focus("cub_energy_revolution", ECO, "Energy Saving Campaign", "lightbulb", 140, "Replace old light bulbs and appliances, and add wind power.").all(&["energy_security"])
            .gives(&[R::Gain(E::EnergyCapacity, 5), R::Tech("wind_farms"), R::Law(S::GreenTransition)]).lean(4),
        focus("cub_deep_port", ECO, "Deep-Water Port", "anchor", 200, "Build a container port with foreign finance, above all from Brazil and China.").any(&["cub_own_account", "cub_one_currency"]).needs(&[C::Year(2012)])
            .gives(&[R::Project("great_port"), R::Offer("BRA", Pact::Trade), R::Offer("CHN", Pact::Trade)]),
        focus("cub_1", SOC, "Medical Missions Abroad", "heart", 130, "Send doctors abroad to earn goodwill and foreign income.").all(&["social_contract"])
            .gives(&[R::Region("africa", 4), R::Region("caribbean", 6), R::Region("latin_america", 4), R::Gain(E::Income, 5)]).lean(14),
        focus("cub_school_seas", SOC, "International Medical School", "student", 140, "Train students from poor communities across the Americas as doctors.").all(&["cub_1"])
            .gives(&[R::Gain(E::EnvoyEffect, 10), R::Gain(E::Prestige, 5), R::Foothold("HTI", 12), R::Tech("open_universities")]),
        focus("cub_hurricane", SOC, "Hurricane Preparedness", "wind", 110, "Improve warnings, shelters and local evacuation plans.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Administration, 4), R::Legitimacy(3)]).lean(4),
        focus("cub_music", SOC, "Traditional Music Tours", "music", 90, "Promote Cuban musicians and recordings abroad.").all(&["social_contract"])
            .gives(&[R::Gain(E::Prestige, 5), R::World(3), R::Factory(Good::Consumer)]),
        focus("cub_faith", SOC, "Religious Opening", "church", 100, "Allow religious groups greater public freedom.").any(&["cub_music", "cub_hurricane"])
            .gives(&[R::Group(G::Faith, 10), R::Unrest(-3), R::Toward("BRA", 4), R::Toward("FRA", 4)]),
        focus("cub_grey_island", SOC, "Ageing Population Plan", "hourglass", 190, "Improve home care and remote medicine as young people leave the island.").any(&["cub_school_seas", "cub_faith"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("telemedicine"), R::Law(S::FamilyCare), R::Gain(E::PublicMood, 1)]),
        focus("cub_order_house", STA, "Revolutionary Old Guard", "crown", 110, "Keep senior posts with trusted veterans of the Revolution.").all(&["open_government"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["cub_new_faces"])
            .gives(&[R::Loyalty(10), R::Wing(Wing::OldGuard, 7), R::Succession(8), R::Group(G::Civic, -4)]),
        focus("cub_new_faces", STA, "Leadership Renewal", "user", 130, "Promote younger officials and prepare an orderly succession.").all(&["open_government"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["cub_order_house"])
            .gives(&[R::Succession(20), R::Wing(Wing::Reform, 7), R::Legitimacy(5)]),
        focus("cub_word_free", STA, "Limited Press Opening", "newspaper", 140, "Allow licensed newspapers to print public criticism, at some risk to Party loyalty.").any(&["cub_new_faces", "cub_own_account"]).open(&[C::Unelected])
            .gives(&[R::Law(S::LicensedPress), R::Group(G::Civic, 8), R::Group(G::Professionals, 6), R::Loyalty(-6), R::Letter("cub_song", 400)]),
        focus("cub_watch_block", STA, "Neighbourhood Surveillance", "eye", 90, "Expand local informant networks, at the cost of trust and private life.").any(&["cub_order_house", "cub_battle"]).open(&[C::Unelected])
            .gives(&[R::Service(B::CounterIntelligence, 12), R::Unrest(-5), R::Group(G::Civic, -7), R::Gain(E::PublicMood, -1)]),
        focus("cub_two_lists", STA, "Competitive Elections", "scroll", 180, "Allow competing candidates, weakening the Party's hold on power.").all(&["cub_word_free"]).open(&[C::Unelected]).needs(&[C::Year(2008)])
            .gives(&[R::Law(S::ParliamentaryRule), R::Loyalty(-14), R::Unrest(6), R::World(7)]).lean(-12),
        focus("cub_free_island", STA, "Multi-Party Democracy", "megaphone", 110, "Legalise opposition parties and hold open elections.").open(&[C::Elected])
            .gives(&[R::Law(S::OpenBallot), R::Legitimacy(10), R::Toward("USA", 18), R::Spirit("cub_reunion")]).lean(14),
        focus("cub_3", WOR, "Oil-for-Doctors Agreement", "lightning", 140, "Exchange medical staff for Venezuelan oil.").all(&["foreign_service"])
            .gives(&[R::Foothold("VEN", 18), R::Factory(Good::Chemicals), R::Gain(E::EnergyCapacity, 5), R::Toward("USA", -5)]).lean(12),
        focus("cub_red_tide", WOR, "Latin American Left Alliance", "waves", 150, "Build ties with left-wing governments, against American opposition.").all(&["cub_3"]).not(&["cub_thaw"])
            .gives(&[R::Region("latin_america", 6), R::Heat(F::Andes, 6), R::Toward("USA", -8), R::Toward("BRA", 6)]),
        focus("cub_thaw", WOR, "Reopened US Embassy", "handshake", 170, "Restore diplomatic relations with the United States.").all(&["foreign_service"]).not(&["cub_red_tide"]).needs(&[C::Any(&[C::Friend("USA", -45), C::Year(2008), C::Elected])])
            .gives(&[R::Toward("USA", 22), R::Embassy("USA"), R::Loyalty(-5), R::Gain(E::Prestige, 4)]),
        mission("cub_open_harbour", WOR, "End of the Embargo", "door_open", "Live without sanctions from any power.").any(&["cub_thaw", "cub_red_tide"])
            .needs(&[C::NoSanctions]).gives(&[R::Spirit("cub_open_water"), R::Gain(E::Approval, 6), R::Gain(E::Prestige, 6)]),
        focus("cub_old_friend_east", WOR, "Ties with Russia and China", "envelope", 130, "Offer trade agreements to Moscow and Beijing.").any(&["summit_circuit", "cub_3"])
            .gives(&[R::Offer("CHN", Pact::Trade), R::Offer("RUS", Pact::Trade), R::Toward("PRK", 4)]).lean(4),
        focus("cub_peace_table", WOR, "Colombian Peace Talks", "peace", 160, "Host negotiations between Colombia's government and guerrillas.").all(&["summit_circuit"])
            .gives(&[R::Talks(F::Andes, 24), R::Heat(F::Andes, -12), R::Foothold("COL", 10), R::Gain(E::Prestige, 6)]).lean(6),
        mission("cub_caribbean", WOR, "Caribbean Health Network", "first_aid", "Hold three Caribbean states in the sphere.").all(&["cub_1"])
            .needs(&[C::Region("caribbean", 3)]).gives(&[R::Gain(E::InfluenceGain, 6), R::Gain(E::Income, 6)]),
        focus("cub_africa_again", WOR, "Southern Africa Partnerships", "medal", 140, "Build on Cuba's role in Angola through trade and diplomacy.").any(&["cub_1", "joint_command"])
            .gives(&[R::Foothold("AGO", 14), R::Toward("ZAF", 10), R::Offer("ZAF", Pact::Trade)]),
        focus("cub_hedgehog", ARM, "Territorial Defence", "castle_turret", 150, "Make invasion costly through fortifications and trained reserves.").all(&["force_review"]).not(&["cub_barracks_business"])
            .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 9), R::Gain(E::Combat, 3)]),
        focus("cub_barracks_business", ARM, "Military-Run Tourism", "briefcase", 130, "Use army-owned hotels to fund procurement, reducing time for training.").all(&["force_review"]).not(&["cub_hedgehog"])
            .gives(&[R::Gain(E::Procurement, 10), R::Gain(E::Income, 7), R::Group(G::Security, 6), R::Gain(E::Army, -4)]),
        focus("cub_wasps", ARM, "Agents in Florida", "binoculars", 160, "Place covert agents among exile groups, risking relations with the United States.").all(&["listening_posts"])
            .gives(&[R::Service(B::CovertAction, 10), R::Service(B::Analysis, 8), R::Toward("USA", -4), R::Commander]),
        focus("cub_base", ARM, "Guantanamo Base Campaign", "map_pin", 200, "Build diplomatic support for the return of the American naval base.").any(&["cub_thaw", "cub_hedgehog", "cub_barracks_business"]).needs(&[C::Year(2016)])
            .gives(&[R::Gain(E::Prestige, 5), R::Region("latin_america", 3), R::Legitimacy(4), R::Gain(E::Influence, 25)]),
    ],
    spirits: &[
        spirit("cub_special_period", "Special Period Shortages", "lightbulb", "Power cuts and shortages continue after the loss of Soviet trade.", &[(E::Income, -10), (E::PublicMood, -1)], End::Open).opening(),
        spirit("cub_two_moneys", "Dual Currency", "coins", "Tourist income helps the economy but increases inequality.", &[(E::Income, 10), (E::PublicMood, -1)], End::Open),
        spirit("cub_open_water", "Trade without Sanctions", "sailboat", "Open trade and travel bring new income.", &[(E::Income, 16), (E::PublicMood, 1)], End::While(C::NoSanctions)),
        spirit("cub_reunion", "Diaspora Return", "airplane", "Family visits, remittances and investment link Cuba with Cubans abroad.", &[(E::Income, 10), (E::EnvoyEffect, 6)], End::While(C::Elected)),
    ],
    letters: &[
        letter("cub_song", "Protest Song Spreads", "A song that rejects an old revolutionary slogan is spreading among young people.", &[
            ("Allow the song", &[R::Group(G::Civic, 7), R::Loyalty(-5), R::Gain(E::Prestige, 3)]),
            ("Suppress the song", &[R::Unrest(6), R::Group(G::Civic, -7), R::Loyalty(4)]),
        ]),
    ],
};
