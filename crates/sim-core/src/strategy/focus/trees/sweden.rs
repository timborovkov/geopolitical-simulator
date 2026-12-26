//! Sweden. Background: public finances repaired after the crisis of the early 1990s, a
//! new pension system, the krona kept outside the euro, the first reactor at Barsebäck
//! closed a month before, church and state separated on the very first day of the
//! campaign, and forces that still prepare for an invasion.
//! Sources: docs/focus-trees.md. Names, choices and effects are authored.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "SWE",
    motto: "A welfare state choosing its place in Europe",
    limbs: ["Industry and Energy", "The Welfare State", "The Riksdag", "Europe and the Baltic", "Total Defence"],
    trunk: [
        local("Expenditure Ceiling", "Parliament fixes total spending three years ahead and keeps a surplus.", &[]),
        local("Nordic Power Exchange", "Trade electricity with the neighbours and strengthen lines to the north.", &[R::Toward("NOR", 4)]),
        local("Norrland Farm Support", "Support dairy and grain farms where the growing season is short.", &[]),
        local("Trade Council Offices", "Help engineering and telecom firms to win orders in new markets.", &[R::Factory(Good::Electronics)]),
        local("Public Access Principle", "Defend the long-standing right of anyone to read official documents.", &[R::Legitimacy(2)]),
        local("Agency Performance Targets", "Independent agencies publish goals and results every year.", &[]),
        local("School and Health Billions", "Raise state grants to municipalities after years of cuts.", &[]),
        local("Global Aid Offices", "Open field offices in the countries that receive most Swedish aid.", &[]),
        local("Conflict Prevention Forum", "Invite governments and researchers to work on preventing wars.", &[R::Gain(E::Prestige, 2)]),
        local("Defence Radio Establishment", "Renew the listening stations around the Baltic Sea.", &[]),
        local("End of Invasion Defence", "Replace the plan against a large invasion with smaller tasks.", &[]),
        local("Unified Defence Command", "Army, navy and air force plan together from one headquarters.", &[]),
    ],
    late: LATE,
    own: &[
        focus("swe_3", ECO, "Broadband for Every Town", "broadcast", 150, "Lay fibre through public networks where private firms see no profit.").all(&["growth_compact"])
            .gives(&[R::Tech("broadband_networks"), R::Gain(E::Research, 2), R::Gain(E::Income, 4)]).lean(12),
        focus("swe_wage_funds", ECO, "Stronger Public Ownership", "factory", 160, "Keep telecoms, mines and power in state hands and invest their profits.").all(&["swe_3"]).not(&["swe_sell"])
            .gives(&[R::Law(S::NationalChampion), R::Factory(Good::Metals), R::Group(G::Labour, 6), R::Group(G::Business, -5)]).lean(2),
        focus("swe_sell", ECO, "Sale of State Companies", "storefront", 130, "Sell shares in telecoms, banks and transport and cut taxes on work.").all(&["swe_3"]).not(&["swe_wage_funds"])
            .gives(&[R::Gain(E::Cash, 40), R::Gain(E::Income, 6), R::Group(G::Business, 6), R::Group(G::Labour, -6)]).lean(2),
        focus("swe_phase_out", ECO, "Nuclear Phase-Out", "leaf", 180, "Close the remaining reactors step by step and replace them with wind and biofuel.").all(&["energy_security"]).not(&["swe_reactors"])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, -4), R::Group(G::Civic, 7), R::World(2)]),
        focus("swe_reactors", ECO, "Reactors Kept in Service", "nuclear_plant", 140, "Repeal the closing date and renew the remaining eleven reactors.").all(&["energy_security"]).not(&["swe_phase_out"])
            .gives(&[R::Gain(E::EnergyCapacity, 8), R::Gain(E::Income, 5), R::Group(G::Labour, 4), R::Group(G::Civic, -7)]),
        focus("swe_exports", ECO, "Engineering and Medicine", "gear", 170, "Finance joint laboratories for vehicles, medicines and telecoms.").any(&["swe_wage_funds", "swe_sell"])
            .gives(&[R::Factory(Good::Vehicles), R::Factory(Good::Pharma), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]).lean(6),
        mission("swe_full_work", ECO, "Return to Full Employment", "briefcase", "Reach approval of sixty with public debt below half of output.").all(&["swe_exports"])
            .needs(&[C::Approval(60), C::DebtBelow(50)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),

        focus("swe_1", SOC, "Maximum Childcare Fee", "heart", 140, "Cap what parents pay for nursery places and guarantee a place.").all(&["social_contract"])
            .gives(&[R::EndSpirit("swe_cuts"), R::Law(S::FamilyLeave), R::Gain(E::Approval, 5), R::Gain(E::Income, -4)]).lean(12),
        focus("swe_choice", SOC, "Free Choice of Welfare", "swap", 140, "Let private schools and clinics compete for the same public money.").all(&["swe_1"]).not(&["swe_common_school"])
            .gives(&[R::Gain(E::Administration, -2), R::Group(G::Professionals, 6), R::Group(G::Labour, -5), R::Gain(E::Production, 2)]).lean(2),
        focus("swe_common_school", SOC, "One School for All", "student", 150, "Stop profits in tax-funded schools and send more money to weak ones.").all(&["swe_1"]).not(&["swe_choice"])
            .gives(&[R::Law(S::NationalSchools), R::Gain(E::Research, 2), R::Group(G::Labour, 5), R::Group(G::Business, -5)]).lean(2),
        focus("swe_suburbs", SOC, "Agreements for the Suburbs", "buildings", 150, "Improve schools, jobs and transport in districts with many newcomers.").any(&["swe_choice", "swe_common_school"])
            .gives(&[R::Unrest(-6), R::Gain(E::PublicMood, 1), R::Group(G::Civic, 4), R::Gain(E::Cash, -20)]).lean(4),
        focus("swe_sami", SOC, "Sami Land Rights", "mountains", 140, "Settle grazing and hunting rights in the north, against landowners' wishes.").all(&["harvest_guarantee"])
            .gives(&[R::Legitimacy(6), R::Toward("NOR", 4), R::Toward("FIN", 4), R::Group(G::Farmers, -5)]),

        focus("swe_church", STA, "Church and State Separated", "church", 100, "Complete the separation that took effect with the new year.").all(&["open_government"])
            .gives(&[R::Legitimacy(4), R::Group(G::Faith, -3), R::Group(G::Civic, 4)]).lean(10),
        focus("swe_regions", STA, "Regional Parliaments", "tree_structure", 180, "Merge the counties into large regions that levy taxes and plan growth.").all(&["swe_church"]).not(&["swe_state"])
            .gives(&[R::Law(S::FederalStates), R::Gain(E::Administration, 4), R::Unrest(-4), R::Group(G::CivilService, -5)]),
        focus("swe_state", STA, "Equal Service Nationwide", "bank", 140, "Keep county governors and equal rules from Scania to Lapland.").all(&["swe_church"]).not(&["swe_regions"])
            .gives(&[R::Gain(E::Administration, 6), R::Group(G::CivilService, 5), R::Party(4), R::Unrest(3)]).lean(4),
        focus("swe_court", STA, "A Constitutional Court", "gavel", 200, "Let judges set aside acts of parliament that break the constitution.").any(&["swe_regions", "swe_state"]).not(&["swe_sovereign"]).open(&[C::Elected])
            .gives(&[R::Law(S::ConstitutionalCourt), R::Legitimacy(6), R::Gain(E::LegislativeSupport, -5), R::Group(G::Professionals, 6)]),
        focus("swe_sovereign", STA, "Parliament Has the Last Word", "megaphone", 140, "Leave the final decision on every law to those whom voters can remove.").any(&["swe_regions", "swe_state"]).not(&["swe_court"]).open(&[C::Elected])
            .gives(&[R::Law(S::LimitedReview), R::Gain(E::LegislativeSupport, 7), R::Party(5), R::Group(G::Professionals, -4)]).lean(4),
        focus("swe_blocs", STA, "Agreement Across the Blocs", "handshake", 150, "Both camps settle pensions, energy and defence for more than one term.").all(&["civil_service"]).open(&[C::Elected])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Gain(E::Influence, 15), R::Party(-5)]).lean(4),
        focus("swe_crisis_rule", STA, "Rule by War Delegation", "siren", 110, "Use powers meant for war to govern without an elected parliament.").open(&[C::Unelected])
            .gives(&[R::Spirit("swe_hush"), R::Loyalty(7), R::World(-8), R::Unrest(7)]).lean(-10),
        focus("swe_riksdag", STA, "Recall of the Riksdag", "calendar", 140, "End emergency powers and elect a new parliament.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-7)]).lean(18),

        focus("swe_2", WOR, "Baltic Sea Cooperation", "waves", 150, "Finance clean water, police and courts around the Baltic Sea.").all(&["foreign_service"])
            .gives(&[R::Toward("EST", 8), R::Toward("LVA", 8), R::Toward("LTU", 6), R::Gain(E::Prestige, 3)]).lean(12),
        focus("swe_krona", WOR, "Krona Kept", "coins", 130, "Keep the currency and an independent bank outside the common currency.").all(&["swe_2"]).not(&["swe_euro"])
            .gives(&[R::Law(S::IndependentBank), R::Gain(E::Income, 5), R::Party(5), R::Toward("DEU", -4), R::Toward("DNK", 4)]).lean(4),
        focus("swe_euro", WOR, "Euro Membership Campaign", "users_three", 170, "Tie the krona to the euro and argue for membership of the currency.").all(&["swe_2"]).not(&["swe_krona"])
            .gives(&[R::Law(S::FixedAnchor), R::Cohesion(3), R::Toward("DEU", 7), R::Toward("FRA", 6), R::Party(-7), R::Letter("swe_no_side", 500)]),
        focus("swe_enlarge", WOR, "Union Open to the East", "door_open", 160, "Press for early membership of the Baltic states and Poland.").any(&["swe_krona", "swe_euro"])
            .gives(&[R::Toward("POL", 8), R::Toward("EST", 5), R::Region("europe", 4), R::Gain(E::Prestige, 4)]).lean(6),
        focus("swe_mediator", WOR, "Mediators and Observers", "peace", 150, "Offer experienced negotiators to governments and rebels alike.").all(&["summit_circuit"])
            .gives(&[R::Gain(E::Prestige, 5), R::Gain(E::Tension, -2), R::Talks(F::Korea, 6), R::Toward("PRK", 5)]).lean(4),
        mission("swe_voice", WOR, "A Voice for Small States", "star", "Reach prestige of forty while the country is at peace.").all(&["swe_enlarge"])
            .needs(&[C::Prestige(40), C::Peace]).gives(&[R::Gain(E::InfluenceGain, 7), R::Gain(E::EnvoyEffect, 6)]),

        focus("swe_free", ARM, "Freedom of Alliances", "shield", 150, "Stay outside military alliances and be able to defend the country alone.").all(&["force_review"]).not(&["swe_alliance"])
            .gives(&[R::Law(S::SelectiveService), R::Gain(E::Readiness, 8), R::Gain(E::EnvoyEffect, 6), R::Toward("FIN", 6), R::Doctrine(Doctrine::Depth)]).lean(6),
        focus("swe_alliance", ARM, "Membership of the Alliance", "handshake", 190, "Give up two centuries outside alliances and apply to join NATO.").all(&["force_review"]).not(&["swe_free"])
            .gives(&[R::JoinOrg("nato"), R::Toward("USA", 8), R::Toward("RUS", -9), R::Party(-9), R::Unrest(4)]).lean(-2),
        focus("swe_fighter", ARM, "Fighter Aircraft Exports", "airplane", 170, "Sell the national fighter abroad so that its makers can go on developing.").any(&["swe_free", "swe_alliance"])
            .gives(&[R::Factory(Good::Arms), R::Gain(E::Air, 8), R::Toward("HUN", 4), R::Toward("CZE", 4)]).lean(4),
        focus("swe_battlegroup", ARM, "Rapid Reaction Battalion", "parachute", 150, "Train volunteers who can leave for a peace mission within weeks.").all(&["joint_command"])
            .gives(&[R::Commander, R::Gain(E::Combat, 5), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -15)]),
    ],
    spirits: &[
        spirit("swe_cuts", "After the Budget Cuts", "receipt", "Schools and hospitals still feel the cuts that repaired the budget in the 1990s.", &[(E::PublicMood, -1), (E::Production, -1)], End::Open).opening(),
        spirit("swe_hush", "Closed Archives", "lock", "Access to public papers has ended, and letters are opened again.", &[(E::Covert, 9), (E::PublicMood, -3), (E::InfluenceGain, -6)], End::Rule),
    ],
    letters: &[
        letter("swe_no_side", "Doubts About the Euro", "Members of the governing party ask to campaign openly against the euro while the government supports it.", &[
            ("Allow both sides to speak", &[R::Legitimacy(5), R::Party(-3), R::Gain(E::LegislativeSupport, -3)]),
            ("Demand a common line", &[R::Gain(E::LegislativeSupport, 3), R::Party(-6), R::Toward("DEU", 3)]),
        ]),
    ],
};
#[rustfmt::skip]
const LATE: FocusLate = FocusLate {
    focuses: &[
        focus("swe_green_steel", ECO, "Steel Without Coal", "leaf", 210, "Test hydrogen in the northern steelworks and build power for it.").all(&["swe_exports"]).needs(&[C::Finished(20)])
            .gives(&[R::Tech("green_hydrogen"), R::Factory(Good::Steel), R::Gain(E::Cash, -40)]).lean(4),
        focus("swe_start_ups", ECO, "Capital for New Firms", "lightbulb", 150, "Ease share options and patents so that young firms stay in the country.").all(&["swe_exports"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("cloud_platforms"), R::Gain(E::Income, 8), R::Group(G::Professionals, 5)]).lean(4),
        focus("swe_asylum_open", SOC, "Generous Asylum", "house", 150, "Admit refugees on humanitarian grounds and spread them over the country.").all(&["swe_suburbs"]).not(&["swe_asylum_strict"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::OpenDoor), R::World(5), R::Gain(E::Prestige, 5), R::Unrest(6), R::Gain(E::Cash, -25)]),
        focus("swe_asylum_strict", SOC, "Limited Asylum", "barricade", 130, "Limit residence to a few years and demand work before families may come.").all(&["swe_suburbs"]).not(&["swe_asylum_open"]).needs(&[C::Finished(14)])
            .gives(&[R::Law(S::SkilledEntry), R::Party(6), R::World(-3), R::Group(G::Civic, -6)]),
        focus("swe_crown", STA, "Limits of Emergency Powers", "scroll", 170, "Write into the constitution who may govern in war, crisis or epidemic.").any(&["swe_court", "swe_sovereign"]).open(&[C::Elected]).needs(&[C::Finished(17)])
            .gives(&[R::Legitimacy(7), R::Gain(E::Administration, 4), R::Service(B::CounterIntelligence, 5)]),
        focus("swe_nordic_council", WOR, "Nordic Common Market", "flag_banner", 180, "Remove the last barriers for people, power and firms between the Nordics.").all(&["swe_enlarge"]).needs(&[C::Finished(16)])
            .gives(&[R::Toward("NOR", 7), R::Toward("DNK", 7), R::Toward("FIN", 7), R::Gain(E::Income, 6)]).lean(4),
        focus("swe_civil_defence", ARM, "Civil Defence Renewed", "first_aid", 170, "Restore shelters, stores and training for a war or a long power failure.").all(&["swe_fighter"]).needs(&[C::Any(&[C::TensionAbove(35), C::Finished(20)])])
            .gives(&[R::Gain(E::Readiness, 10), R::Legitimacy(4), R::Gain(E::Cash, -25), R::Tech("hardened_state")]),
        focus("swe_submarines", ARM, "Submarines for Shallow Water", "anchor", 200, "Build quiet submarines in Karlskrona for the Baltic Sea.").any(&["swe_fighter", "swe_battlegroup"]).needs(&[C::Finished(19)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 10), R::Gain(E::Cash, -35)]),
    ],
    spirits: &[],
    letters: &[],
};
