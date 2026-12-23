//! Germany. Background: ten years after reunification, strong exports, slow growth, high
//! unemployment in the east, a new capital, and deep caution about using force.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "DEU",
    motto: "Slow to start, hard to stop",
    limbs: ["The Workbench", "East and West", "The Basic Law", "The Middle of Europe", "The Bundeswehr"],
    trunk: [
        local("The Alliance for Jobs", "Bosses, unions and ministers around one table until the biscuits run out.", &[]),
        local("Pipes and Prudence", "Gas from one neighbour, current from another, storage under the heath.", &[]),
        local("Clean Fields", "Smaller stalls, better feed, fewer headlines.", &[R::Group(G::Farmers, 4), R::Group(G::Civic, 4)]),
        local("World Champion of Exports", "Machines that make the machines that make everything.", &[R::Factory(Good::Machinery)]),
        local("The Glass Dome", "Voters walk above the chamber and look down at their deputies.", &[]),
        local("Forms That Fit on One Page", "A national effort. The instructions run to forty.", &[]),
        local("The Social Partnership", "Nobody gets everything. Everybody gets the minutes.", &[R::Group(G::Labour, 4), R::Group(G::Business, 3)]),
        local("From Bonn to Berlin", "New desks, new neighbours, same careful sentences.", &[]),
        local("The Reliable Partner", "Never dazzling, always on time.", &[R::Toward("FRA", 5)]),
        local("The Service by the Isar", "Listening, within the limits of a very thorough law.", &[]),
        local("A Parliamentary Army", "The chamber votes before the soldier marches.", &[R::Legitimacy(2)]),
        local("Deployable Brigades", "The tanks were built for home. The missions are not at home.", &[]),
    ],
    late: super::late::DEU,
    own: &[
        focus("deu_1", ECO, "Agenda of Renewal", "factory", 160, "Shorter benefits, more jobs, a furious party conference.").all(&["growth_compact"]).not(&["deu_solidarity"])
            .gives(&[R::Law(S::WorkTested), R::Spirit("deu_jobs"), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, -9), R::Letter("deu_monday", 120)]).lean(10),
        focus("deu_solidarity", ECO, "Solidarity Pays", "hand_heart", 150, "Spend in the slump, share in the boom.").all(&["growth_compact"]).not(&["deu_1"])
            .gives(&[R::Law(S::SocialInsurance), R::Gain(E::Cash, -40), R::Gain(E::PublicMood, 2), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, 7)]),
        focus("deu_hidden", ECO, "Hidden Champions", "gear", 140, "Four thousand firms you have never heard of own four thousand markets.").all(&["export_offensive"])
            .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Chemicals), R::Tech("computer_aided_design")]).lean(6),
        focus("deu_2", ECO, "Energiewende", "lightning", 180, "The word is untranslatable. So is the bill.").all(&["energy_security"]).not(&["deu_pipeline"])
            .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 6), R::Group(G::Civic, 7), R::Group(G::Business, -4)]).lean(6),
        focus("deu_pipeline", ECO, "A Pipe under the Baltic", "drop", 160, "Cheap, straight and quick. What could be political about a pipe?").all(&["energy_security"]).not(&["deu_2"])
            .gives(&[R::Treaty("RUS", D::Investment, D::Energy), R::Spirit("deu_cheap_gas"), R::Toward("RUS", 8), R::Region("europe", -3)]),
        focus("deu_storage", ECO, "When the Wind Rests", "lightning", 190, "Every cellar a battery, every roof a power station.").any(&["deu_2", "deu_pipeline"]).needs(&[C::Year(2014)])
            .gives(&[R::Tech("grid_batteries"), R::Project("power_spine"), R::Gain(E::EnergyCapacity, 6)]),
        focus("deu_factory_four", ECO, "The Talking Factory", "robot", 200, "The drill tells the lathe, the lathe tells the lorry.").all(&["deu_hidden"]).needs(&[C::Year(2012)])
            .gives(&[R::Tech("industrial_robotics"), R::Method(Good::Machinery, PlantMethod::Automated), R::Gain(E::Production, 2)]),
        mission("deu_surplus", ECO, "The Eternal Surplus", "receipt", "Sell more machines and vehicles than you buy, with debt below two thirds of output.").all(&["deu_hidden"])
            .needs(&[C::Exports(Good::Machinery), C::Exports(Good::Vehicles), C::DebtBelow(66)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
        focus("deu_blossoming", SOC, "Blossoming Landscapes", "plant", 160, "Restored squares, new motorways, half-empty flats. Try again, with jobs.").all(&["social_contract"])
            .gives(&[R::Factory(Good::Electronics), R::Unrest(-5), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20)]).lean(8),
        focus("deu_new_germans", SOC, "New Germans", "key", 120, "Born here, schooled here, now with the passport to match.").all(&["social_contract"]).not(&["deu_leitkultur"])
            .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 7), R::Group(G::Civic, 5), R::Group(G::Faith, -5)]).lean(4),
        focus("deu_leitkultur", SOC, "House Rules", "house", 110, "A long debate about what everyone is supposed to have in common.").all(&["social_contract"]).not(&["deu_new_germans"])
            .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Civic, -6), R::Party(6)]),
        focus("deu_schools", SOC, "The Shock of the Test", "student", 140, "The country of poets comes twenty-first in reading.").any(&["deu_new_germans", "deu_leitkultur", "deu_blossoming"])
            .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3)]),
        focus("deu_grey", SOC, "A Country of Grandparents", "heart", 190, "More candles on every cake, fewer hands in every factory.").all(&["deu_schools"]).needs(&[C::Year(2015)])
            .gives(&[R::Tech("care_robotics"), R::Gain(E::Income, 6), R::Gain(E::PublicMood, 1)]),
        focus("deu_grand_coalition", STA, "The Grand Coalition", "handshake", 110, "Two big parties share one small sofa.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_clear_colours"])
            .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::Centre, 7), R::Legitimacy(3)]),
        focus("deu_clear_colours", STA, "Clear Colours", "flag", 90, "Two camps, one winner, sharper posters.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_grand_coalition"])
            .gives(&[R::Party(14), R::Wing(Wing::Reform, 5), R::Gain(E::LegislativeSupport, -4)]),
        focus("deu_states", STA, "Sixteen Stubborn States", "map", 140, "Untangle who pays for what. Bring sandwiches.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 5)]),
        focus("deu_brake", STA, "The Debt Brake", "vault", 130, "No new loans, says the constitution. The minister frames the page.").any(&["deu_grand_coalition", "deu_states"]).needs(&[C::Year(2008)])
            .gives(&[R::Spirit("deu_black_zero"), R::Group(G::Labour, -4)]),
        focus("deu_dark_hour", STA, "Suspended Sentences", "siren", 60, "The Basic Law is laid in a drawer. Everyone remembers the last time.").open(&[C::Unelected])
            .gives(&[R::Spirit("deu_drawer"), R::World(-10), R::Unrest(-5), R::Infamy(5)]).lean(-10),
        focus("deu_never_again", STA, "Never Again", "scales", 90, "Take it out of the drawer. Read article one aloud.").open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Gain(E::Approval, 8), R::Gain(E::Prestige, 5)]).lean(20),
        focus("deu_3", WOR, "Heart of Europe", "flag", 140, "Nine neighbours, and for once all of them are friends.").all(&["foreign_service"])
            .gives(&[R::Cohesion(10), R::Region("europe", 4), R::Gain(E::Income, 6)]).lean(12),
        focus("deu_union", WOR, "Ever Closer", "arrows_merge", 180, "One market, one coin, and perhaps one day one telephone number.").all(&["deu_3"]).not(&["deu_paymaster"]).open(&[C::Bloc(BlocKind::Economic)])
            .gives(&[R::Spirit("deu_union"), R::Toward("FRA", 10), R::Letter("deu_bailout", 2600)]).lean(5),
        focus("deu_paymaster", WOR, "Not the Paymaster", "hand_coins", 130, "Friendship is one thing. The transfer order is another.").all(&["deu_3"]).not(&["deu_union"])
            .gives(&[R::Gain(E::Income, 12), R::Cohesion(-8), R::Toward("FRA", -8), R::Gain(E::Approval, 3)]),
        focus("deu_east", WOR, "The Eastern Door", "door_open", 150, "The line that ran through Germany becomes a line nobody notices.").any(&["deu_union", "deu_paymaster"])
            .gives(&[R::Region("europe", 5), R::Foothold("POL", 12), R::Foothold("CZE", 12)]),
        mission("deu_neighbours", WOR, "Surrounded by Friends", "users_four", "Hold five European states in the sphere.").all(&["deu_east"])
            .needs(&[C::Region("europe", 5)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Factory(Good::Vehicles)]),
        focus("deu_ostpolitik", WOR, "Change through Trade", "handshake", 140, "Sell them turbines. Values travel free with the spare parts.").all(&["summit_circuit"])
            .gives(&[R::Offer("RUS", Pact::Trade), R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade)]).lean(5),
        focus("deu_council", WOR, "A Seat of One's Own", "bank", 180, "Pays like a great power, sits like a guest.").all(&["deu_ostpolitik"])
            .needs(&[C::Prestige(45), C::InfamyBelow(15)]).gives(&[R::Gain(E::Prestige, 5), R::Gain(E::InfluenceGain, 5), R::Toward("JPN", 6), R::Toward("IND", 6)]),
        focus("deu_civil_power", ARM, "Civilian Power", "dove", 120, "Field hospitals, water pumps and policemen on loan.").all(&["force_review"]).not(&["deu_turning"])
            .gives(&[R::Gain(E::EnvoyEffect, 10), R::Talks(F::Balkans, 14), R::Gain(E::Prestige, 4), R::Heat(F::Balkans, -10)]).lean(14),
        focus("deu_turning", ARM, "The Turning of the Times", "shield_star", 180, "A long silence in the chamber, then a very large number.").all(&["force_review"]).not(&["deu_civil_power"])
            .needs(&[C::Any(&[C::TensionAbove(45), C::Hot(F::Balkans, 60), C::Year(2014)])]).gives(&[R::Gain(E::Army, 12), R::Gain(E::Air, 8), R::Factory(Good::Arms), R::Group(G::Civic, -6), R::Gain(E::Cash, -40)]),
        focus("deu_citizens", ARM, "Citizens in Uniform", "users", 110, "Do orders bind a conscience? The manual says think first.").any(&["deu_civil_power", "deu_turning", "joint_command"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Readiness, 8), R::Commander]),
        focus("deu_shield_europe", ARM, "Shield of the Middle", "shield_chevron", 200, "If the centre holds, the rest can sleep.").any(&["deu_citizens", "deu_turning"]).needs(&[C::Year(2018), C::Allies(2)])
            .gives(&[R::Tech("missile_defence"), R::Doctrine(Doctrine::Depth), R::Cohesion(8)]),
    ],
    spirits: &[
        spirit("deu_sick_man", "Sick Man of Europe", "first_aid", "Four million people are looking for work.", &[(E::Income, -8), (E::PublicMood, -1)], End::Open).opening(),
        spirit("deu_jobs", "The Job Miracle", "suitcase", "Everyone works. Some of them twice.", &[(E::Income, 14), (E::PublicMood, -1)], End::Years(12)),
        spirit("deu_cheap_gas", "Gas at a Friendly Price", "gas_pump", "Very friendly. Almost suspiciously friendly.", &[(E::Income, 10), (E::Production, 2)], End::While(C::Friend("RUS", 0))),
        spirit("deu_black_zero", "The Black Zero", "vault", "A finance minister smiles. The bridges do not.", &[(E::Income, 10), (E::Production, -1)], End::Years(10)),
        spirit("deu_drawer", "The Closed Drawer", "lock", "Nobody makes jokes in the tram.", &[(E::Covert, 12), (E::PublicMood, -2), (E::InfluenceGain, -5)], End::Rule),
        spirit("deu_union", "Ever Closer Union", "flag", "The motorway has no customs shed.", &[(E::Income, 8), (E::InfluenceGain, 4)], End::While(C::Bloc(BlocKind::Economic))),
    ],
    letters: &[
        letter("deu_monday", "Monday Marches", "In the eastern towns they march on Mondays again, with candles and very rude placards.", &[
            ("Soften the edges", &[R::Unrest(-5), R::Gain(E::Income, -4), R::Party(6)]),
            ("Explain it once more, slowly", &[R::Unrest(5), R::Party(-12)]),
        ]),
        letter("deu_bailout", "A Neighbour Is Out of Cash", "A southern partner cannot pay its pensions. Everybody is looking at Berlin.", &[
            ("Pay, with conditions", &[R::Gain(E::Cash, -45), R::Cohesion(10), R::Region("europe", 3), R::Party(-8)]),
            ("Let the rules decide", &[R::Cohesion(-12), R::Region("europe", -3), R::Party(8)]),
        ]),
    ],
};
