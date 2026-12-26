//! Greece. Background: the drachma tied to the euro and an entry examination close,
//! public debt near a full year's output, Athens chosen for the Summer Games, the
//! earthquake of September 1999 and the help that followed it, a revision of the
//! constitution before parliament, and an open dispute over a neighbour's name.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "GRC",
    motto: "Between the euro, the islands and the Balkans",
    limbs: ["Drachma and Debt", "Towns and Islands", "The Hellenic Republic", "Balkans and Aegean", "The Armed Forces"],
    trunk: [
        local("Audit of Public Accounts", "Count the debts of ministries, hospitals and state firms in one ledger.", &[]),
        local("Island Power Cables", "Connect the islands to the mainland and replace their diesel plants.", &[]),
        local("Quality Marks for Farm Goods", "Bottle oil and pack cheese and fruit at home instead of selling in bulk.", &[R::Group(G::Farmers, 4)]),
        local("Shipping and Tourism Credit", "Lend to ferry lines, yards and hotels that earn foreign currency.", &[R::Factory(Good::Services)]),
        local("Citizens' Service Centres", "One counter handles papers that now need visits to several offices.", &[]),
        local("Examinations for Public Posts", "Fill public posts by examination and not through a deputy's letter.", &[]),
        local("Minimum Pension Supplement", "Raise the lowest pensions, above all in villages.", &[]),
        local("Diplomats for the Balkans", "Reopen consulates and send trade officers to the northern neighbours.", &[]),
        local("Thessaloniki Balkan Meetings", "Invite the governments of the region to plan roads and trade.", &[R::Region("europe", 2)]),
        local("Aegean Radar Network", "Join the radar of islands and ships in one picture.", &[]),
        local("Review of Arms Purchases", "Publish needs and prices before large weapons are ordered.", &[]),
        local("Joint Staff in Athens", "Give the joint staff command over all three services.", &[]),
    ],
    late: LATE,
    own: &[
        focus("grc_3", ECO, "Lower Inflation", "percent", 140, "Hold pay and prices down through agreements with unions and firms.").all(&["growth_compact"])
            .gives(&[R::EndSpirit("grc_drachma"), R::Gain(E::Income, 4), R::Gain(E::Approval, -3)]).lean(12),
        focus("grc_euro", ECO, "Euro Entry Programme", "users_three", 160, "Meet the limits on deficit and prices and ask to join the currency.").all(&["grc_3"]).not(&["grc_keep_drachma"])
            .gives(&[R::Law(S::FixedAnchor), R::Spirit("grc_cheap_credit"), R::Cohesion(4), R::Toward("DEU", 5), R::Toward("FRA", 5), R::Letter("grc_ledger", 1300)]).lean(6),
        focus("grc_keep_drachma", ECO, "Drachma Kept", "coins", 140, "Stay outside the euro and let the exchange rate absorb shocks.").all(&["grc_3"]).not(&["grc_euro"])
            .gives(&[R::Law(S::IndependentBank), R::Gain(E::Production, 2), R::Toward("DEU", -4), R::Group(G::Business, -5), R::Group(G::Labour, 4)]),
        focus("grc_tax_office", ECO, "Tax Collection Reform", "receipt", 160, "Cross-check incomes, property and yachts, whoever owns them.").any(&["grc_euro", "grc_keep_drachma"])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::Administration, 3), R::Group(G::Professionals, -7), R::Party(-4)]).lean(6),
        focus("grc_lignite", ECO, "Lignite Plants Renewed", "stack", 150, "Rebuild the lignite plants of Macedonia, which give cheap and dirty power.").all(&["energy_security"]).not(&["grc_gas"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Group(G::Labour, 5), R::Group(G::Civic, -6)]),
        focus("grc_gas", ECO, "Gas and Wind Instead", "leaf", 170, "Bring gas by pipe and ship and put wind farms on the islands.").all(&["energy_security"]).not(&["grc_lignite"])
            .gives(&[R::Tech("wind_farms"), R::Tech("combined_cycle"), R::Gain(E::EnergyCapacity, 5), R::Group(G::Labour, -4)]).lean(2),
        mission("grc_sound_books", ECO, "Debt Under Control", "check_circle", "Bring public debt below half of output with approval of fifty.").all(&["grc_tax_office"])
            .needs(&[C::DebtBelow(50), C::Approval(50)]).gives(&[R::Gain(E::Income, 10), R::Legitimacy(5)]),

        focus("grc_quake", SOC, "Rebuilding After the Quake", "house", 140, "House the families of the Athens earthquake and check unsafe buildings.").all(&["social_contract"])
            .gives(&[R::EndSpirit("grc_tremor"), R::Gain(E::Approval, 4), R::Gain(E::Cash, -20)]).lean(12),
        focus("grc_games", SOC, "Full Olympic Programme", "trophy", 200, "Build new venues, a tram and roads for the Games that Athens was given.").all(&["grc_quake"]).not(&["grc_modest"])
            .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::Income, 5), R::Gain(E::Cash, -55), R::Group(G::Business, 5)]).lean(4),
        focus("grc_modest", SOC, "Low-Cost Games", "scales", 150, "Use existing halls and temporary stands, and spend the rest on suburbs.").all(&["grc_quake"]).not(&["grc_games"])
            .gives(&[R::Gain(E::Prestige, 3), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -15), R::Group(G::Business, -4)]),
        focus("grc_newcomers", SOC, "Papers for Migrants", "users", 140, "Register the many Albanians and others who already work in the country.").any(&["grc_games", "grc_modest"])
            .gives(&[R::Law(S::GuestWorkers), R::Toward("ALB", 9), R::Gain(E::Income, 5), R::Party(-4)]).lean(4),
        focus("grc_forests", SOC, "Forest and Land Register", "tree", 160, "Map every plot so that burnt forest cannot be sold as building land.").all(&["harvest_guarantee"])
            .gives(&[R::Law(S::CleanAir), R::Gain(E::Administration, 4), R::Group(G::Business, -4), R::Legitimacy(3)]).lean(4),

        focus("grc_1", STA, "Revision of the Constitution", "scroll", 140, "Continue the revision begun by parliament and hear every party.").all(&["open_government"])
            .gives(&[R::Legitimacy(4), R::Gain(E::Influence, 10)]).lean(12),
        focus("grc_president", STA, "Directly Elected President", "crown", 200, "Give voters the choice of president and return powers to the office.").all(&["grc_1"]).not(&["grc_parliament", "grc_regions"]).open(&[C::Elected])
            .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Administration, 4), R::Gain(E::LegislativeSupport, -5), R::Group(G::Civic, -4)]),
        focus("grc_parliament", STA, "Rights and Independent Bodies", "gavel", 170, "Protect courts, data and broadcasting from the government of the day.").all(&["grc_1"]).not(&["grc_president", "grc_regions"]).open(&[C::Elected])
            .gives(&[R::Law(S::IndependentCourts), R::Law(S::DataRights), R::Legitimacy(6), R::Group(G::Civic, 5)]).lean(4),
        focus("grc_regions", STA, "Elected Regions", "map_pin", 170, "Move money and planning from Athens to elected regions and islands.").all(&["grc_1"]).not(&["grc_president", "grc_parliament"]).open(&[C::Elected])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-5), R::Gain(E::Administration, -2), R::Region("europe", 2)]),
        focus("grc_clean_hands", STA, "Inquiry into Public Contracts", "scales", 150, "Examine contracts for roads, arms and phones, also those of our friends.").any(&["grc_president", "grc_parliament", "grc_regions"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(7), R::Party(-7), R::Group(G::Business, -5)]).lean(2),
        focus("grc_november", STA, "Case Against November 17", "detective", 140, "Reopen every file on the armed group and ask allies for technical help.").all(&["civil_service"])
            .gives(&[R::Service(B::CounterIntelligence, 9), R::Toward("USA", 4), R::Toward("GBR", 4), R::Group(G::Security, 4)]).lean(4),
        focus("grc_colonels", STA, "Rule by the Officers", "siren", 110, "Govern with tanks and decrees, as from 1967 to 1974.").open(&[C::Unelected])
            .gives(&[R::Spirit("grc_junta"), R::Loyalty(7), R::World(-8), R::Unrest(8)]).lean(-12),
        focus("grc_metapolitefsi", STA, "Second Return to Democracy", "calendar", 140, "Free prisoners, legalise all parties and elect a new parliament.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("grc_2", WOR, "Investment in the Balkans", "path", 150, "Finance banks, roads and phones in the countries to the north.").all(&["foreign_service"])
            .gives(&[R::Toward("BGR", 7), R::Toward("ROU", 6), R::Toward("SRB", 6), R::Gain(E::Income, 5)]).lean(12),
        focus("grc_thaw", WOR, "Earthquake Friendship", "handshake", 150, "Build on the help both countries gave in 1999 and talk with Ankara.").all(&["grc_2"]).not(&["grc_line"])
            .gives(&[R::Toward("TUR", 14), R::Offer("TUR", Pact::Nonaggression), R::Gain(E::Prestige, 4), R::Gain(E::Tension, -2)]).lean(6),
        focus("grc_line", WOR, "Firm Line in the Aegean", "waves", 130, "Answer every flight and every claim, and make help for Ankara conditional.").all(&["grc_2"]).not(&["grc_thaw"])
            .gives(&[R::Toward("TUR", -9), R::Party(7), R::Gain(E::Readiness, 6), R::Gain(E::Tension, 2), R::Toward("CYP", 7)]),
        focus("grc_name_deal", WOR, "Compromise on the Name", "signature", 160, "Accept a compound name for the northern neighbour, for all uses.").all(&["summit_circuit"]).not(&["grc_name_no"])
            .gives(&[R::Toward("MKD", 16), R::Talks(F::Balkans, 10), R::Gain(E::Prestige, 4), R::Party(-9), R::Unrest(4)]),
        focus("grc_name_no", WOR, "No Use of the Name", "flag", 120, "Refuse any name that contains the word Macedonia and block its bids.").all(&["summit_circuit"]).not(&["grc_name_deal"])
            .gives(&[R::Toward("MKD", -8), R::Party(7), R::Group(G::Faith, 6), R::Heat(F::Balkans, 3), R::World(-2)]).lean(2),
        focus("grc_cyprus", WOR, "Cyprus into the Union", "sailboat", 160, "Support the accession of Cyprus and talks between its two communities.").any(&["grc_thaw", "grc_line"])
            .gives(&[R::Toward("CYP", 12), R::Toward("GBR", 3), R::Region("europe", 3), R::Letter("grc_cyprus_plan", 700)]).lean(4),

        focus("grc_fewer_arms", ARM, "Smaller Arms Budget", "dove", 140, "Cut orders and service time and move the money to schools.").all(&["force_review"]).not(&["grc_new_arms"])
            .gives(&[R::Gain(E::Income, 7), R::Gain(E::Procurement, -4), R::Group(G::Security, -7), R::Gain(E::PublicMood, 1)]),
        focus("grc_new_arms", ARM, "Large Arms Programme", "airplane", 170, "Order fighters, tanks and submarines, paid with new debt.").all(&["force_review"]).not(&["grc_fewer_arms"])
            .gives(&[R::Gain(E::Air, 9), R::Gain(E::Navy, 7), R::Gain(E::Cash, -50), R::Toward("TUR", -4)]),
        focus("grc_islands", ARM, "Island Garrisons", "castle_turret", 140, "Train mobile units that can reach any island within a day.").any(&["grc_fewer_arms", "grc_new_arms"])
            .gives(&[R::Doctrine(Doctrine::Manoeuvre), R::Gain(E::Readiness, 6), R::Commander]).lean(4),
        mission("grc_quiet_sea", WOR, "Quiet Aegean", "peace", "Have opinion of thirty with Turkey while the country is at peace.").all(&["grc_thaw"])
            .needs(&[C::Friend("TUR", 30), C::Peace]).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 6)]),
    ],
    spirits: &[
        spirit("grc_drachma", "Expensive Drachma Loans", "percent", "Interest on the public debt takes a large part of the budget.", &[(E::Income, -7)], End::Open).opening(),
        spirit("grc_tremor", "Athens After the Earthquake", "house", "Families in the north-west of Athens still live in tents and containers.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("grc_cheap_credit", "Lower Interest Rates", "bank", "Lenders treat Greek bonds almost like those of the strongest members.", &[(E::Income, 9), (E::Production, -1)], End::Years(8)),
        spirit("grc_junta", "Officers in Power", "lock", "Censors sit in every newspaper, and opponents are sent to the islands.", &[(E::Covert, 10), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("grc_ledger", "Unreported Military Orders", "The statistics office has found arms purchases that were never counted in the deficit reported to Brussels.", &[
            ("Publish the true figures", &[R::Legitimacy(7), R::Toward("DEU", -4), R::Gain(E::Income, -5), R::Party(-6)]),
            ("Keep the matter internal", &[R::Legitimacy(-7), R::Gain(E::Administration, -3), R::Party(3)]),
        ]),
        letter("grc_cyprus_plan", "Draft Settlement for Cyprus", "Mediators send a draft for one state with two parts. Both sides on the island dislike some of it.", &[
            ("Recommend the draft", &[R::Toward("TUR", 7), R::Toward("CYP", -4), R::Gain(E::Prestige, 5), R::Party(-5)]),
            ("Leave the decision to Nicosia", &[R::Toward("CYP", 7), R::Toward("TUR", -3), R::Party(3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("grc_ports", ECO, "Piraeus Container Terminals", "package", 180, "Lease piers to foreign operators and link the port to the railway.").all(&["grc_tax_office"]).not(&["grc_public_ports"]).needs(&[C::Finished(14)])
            .gives(&[R::Tech("container_logistics"), R::Gain(E::Income, 9), R::Toward("CHN", 6), R::Group(G::Labour, -7)]),
        focus("grc_public_ports", ECO, "Ports in Public Hands", "anchor", 160, "Modernise the ports with public money and keep the dockers' contracts.").all(&["grc_tax_office"]).not(&["grc_ports"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Income, 4), R::Group(G::Labour, 7), R::Gain(E::Navy, 3), R::Gain(E::Cash, -25)]),
        focus("grc_debt", ECO, "Talks with Creditors", "chats", 180, "Ask for longer terms and lower interest before the money runs out.").any(&["grc_tax_office", "export_offensive"]).needs(&[C::DebtAbove(100)])
            .gives(&[R::Gain(E::Income, 12), R::Gain(E::Approval, -6), R::Unrest(6), R::Toward("DEU", -5)]),
        focus("grc_health", SOC, "One Health Fund", "first_aid", 170, "Merge dozens of sickness funds into one with equal rights for all.").all(&["grc_newcomers"]).needs(&[C::Finished(15)])
            .gives(&[R::Law(S::HealthFunds), R::Gain(E::PublicMood, 1), R::Gain(E::Administration, 4), R::Group(G::Professionals, -4)]).lean(4),
        focus("grc_return", SOC, "Graduates Come Home", "graduation", 160, "Offer posts and laboratories to researchers who left the country.").any(&["grc_newcomers", "grc_forests"]).needs(&[C::Finished(18)])
            .gives(&[R::Gain(E::Research, 4), R::Tech("open_universities"), R::Gain(E::Cash, -20)]).lean(4),
        focus("grc_church", STA, "Church and State Agreement", "church", 160, "Settle property and pay of the clergy and end the oath in office.").all(&["grc_clean_hands"]).needs(&[C::Finished(17)])
            .gives(&[R::Legitimacy(5), R::Group(G::Faith, -8), R::Group(G::Civic, 7), R::Gain(E::Cash, 15)]),
        focus("grc_seabed", WOR, "Seabed Boundaries", "map", 190, "Agree on sea zones with Italy, Albania, Egypt and Libya.").all(&["grc_cyprus"]).needs(&[C::Finished(18)])
            .gives(&[R::Toward("ITA", 6), R::Toward("EGY", 6), R::Toward("LBY", 4), R::Tech("horizontal_drilling")]),
        focus("grc_reserve", ARM, "Professional Core Units", "medal", 170, "Staff ships, aircraft and special units with long-serving volunteers.").all(&["grc_islands"]).needs(&[C::Finished(20)])
            .gives(&[R::Law(S::SelectiveService), R::Tech("professional_core"), R::Gain(E::Combat, 6)]),
    ],
    spirits: &[],
    letters: &[],
};
