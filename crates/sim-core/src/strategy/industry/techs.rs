//! The technology tree: five branches over six eras, 2000 to about 2040.
//!
//! Names, costs, dates and effects are AUTHORED GAME VALUES. Later eras are
//! speculative; earlier ones follow the general order in which such things spread.
use super::*;

simple_enum!(
    TechBranch { Industry => "Industry", Computing => "Computing", Energy => "Energy",
        Society => "Society", Defence => "Defence" }
);
/// Year from which each era can be researched without a premium.
pub const ERA_YEARS: [u32; 6] = [1995, 2000, 2007, 2015, 2024, 2032];
/// Research points for one technology of each era.
const ERA_COST: [i32; 6] = [450, 1200, 1900, 2800, 3900, 5200];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TechEffect {
    /// Percent more output from one industry.
    Output(Good, i32),
    /// Lets a country found an industry it does not have.
    Unlock(Good),
    Method(PlantMethod),
    /// Percent more usable deposits.
    Deposits(Good, i32),
    /// Percent less of a good needed at home.
    Saves(Good, i32),
    /// Percent faster construction.
    BuildSpeed(i32),
    Crew,
    /// Percent less industrial smoke.
    CleanAir(i32),
    /// One-off standing on completion.
    Prestige(i32),
    /// A lasting national modifier.
    Nation(EffectKind, i32),
}
#[derive(Clone, Copy, Debug)]
pub struct Tech {
    pub key: &'static str,
    pub name: &'static str,
    pub branch: TechBranch,
    pub era: usize,
    /// Column in the tree, 0 to 2.
    pub lane: usize,
    pub icon: &'static str,
    pub text: &'static str,
    pub requires: &'static [&'static str],
    /// Choosing one closes the other.
    pub excludes: Option<&'static str>,
    pub effects: &'static [TechEffect],
}
impl Tech {
    pub fn cost(&self) -> i32 {
        ERA_COST[self.era]
    }
    pub fn year(&self) -> u32 {
        ERA_YEARS[self.era]
    }
}
pub fn tech(key: &str) -> Option<&'static Tech> {
    TECHS.iter().find(|t| t.key == key)
}
use EffectKind as K;
use TechBranch::{Computing, Defence, Energy, Society};
use TechEffect::*;
#[allow(clippy::too_many_arguments)]
const fn t(
    key: &'static str,
    name: &'static str,
    branch: TechBranch,
    era: usize,
    lane: usize,
    icon: &'static str,
    text: &'static str,
    requires: &'static [&'static str],
    effects: &'static [TechEffect],
) -> Tech {
    Tech {
        key,
        name,
        branch,
        era,
        lane,
        icon,
        text,
        requires,
        excludes: None,
        effects,
    }
}
const fn either(mut tech: Tech, other: &'static str) -> Tech {
    tech.excludes = Some(other);
    tech
}
const I: TechBranch = TechBranch::Industry;
#[rustfmt::skip]
pub static TECHS: [Tech; 60] = [
    // ---- Industry
    t("precision_engineering", "Precision Engineering", I, 0, 1, "wrench", "Parts that fit the first time.", &[], &[Unlock(Good::Vehicles)]),
    t("lean_production", "Lean Production", I, 1, 0, "car", "Stop the line when something is wrong. Nothing waits in a warehouse.", &["precision_engineering"], &[Output(Good::Vehicles, 7), Output(Good::Machinery, 6)]),
    t("container_logistics", "Container Logistics", I, 1, 1, "package", "One steel box, every port, no unpacking.", &["precision_engineering"], &[Nation(K::Production, 2), Output(Good::Consumer, 4)]),
    t("advanced_alloys", "Advanced Alloys", I, 1, 2, "stack", "Lighter, stronger, and somebody has the recipe.", &["precision_engineering"], &[Output(Good::Steel, 8), Output(Good::Metals, 6)]),
    t("industrial_robotics", "Industrial Robotics", I, 2, 0, "robot", "Arms that never tire and never strike.", &["lean_production", "microelectronics"], &[Method(PlantMethod::Automated)]),
    t("supply_networks", "Global Supply Networks", I, 2, 1, "globe", "Forty suppliers in nineteen countries, one delivery date.", &["container_logistics"], &[Nation(K::Production, 3)]),
    t("specialty_chemicals", "Specialty Chemicals", I, 2, 2, "flask", "Small batches, large margins.", &["advanced_alloys"], &[Output(Good::Chemicals, 10)]),
    t("printed_parts", "Printed Parts", I, 3, 0, "cube", "Send the drawing, not the component.", &["industrial_robotics"], &[Output(Good::Machinery, 10), Output(Good::Arms, 6)]),
    t("modular_construction", "Modular Construction", I, 3, 1, "lego", "Factories arrive on lorries and bolt together.", &["supply_networks"], &[BuildSpeed(15), Crew]),
    t("circular_materials", "Circular Materials", I, 3, 2, "swap", "Yesterday's cars are tomorrow's beams.", &["specialty_chemicals"], &[Saves(Good::Metals, 15), CleanAir(10)]),
    t("autonomous_factories", "Autonomous Factories", I, 4, 0, "gear_six", "The night shift has no people on it. Nor has the day shift.", &["printed_parts", "machine_learning"], &[Method(PlantMethod::Smart)]),
    t("nanomaterials", "Nanomaterials", I, 4, 2, "hexagon", "Matter arranged to order.", &["circular_materials"], &[Output(Good::Chemicals, 10), Output(Good::Electronics, 8)]),
    t("molecular_assembly", "Molecular Assembly", I, 5, 1, "atom", "Making things from the bottom up.", &["autonomous_factories", "nanomaterials"], &[Nation(K::Production, 7), Prestige(5)]),
    // ---- Computing
    t("microelectronics", "Microelectronics", Computing, 0, 0, "cpu", "The first clean room in the country.", &[], &[Unlock(Good::Electronics)]),
    t("packet_networks", "Packet Networks", Computing, 0, 2, "wifi_high", "Computers that talk to each other.", &[], &[Unlock(Good::Services)]),
    t("deep_submicron_chips", "Deep Submicron Chips", Computing, 1, 0, "circuitry", "Twice the logic on the same sliver of sand.", &["microelectronics"], &[Output(Good::Electronics, 8)]),
    t("electronic_government", "Electronic Government", Computing, 1, 1, "bank", "The form is online. So is the queue.", &["packet_networks"], &[Nation(K::Income, 6), Nation(K::PublicMood, 1)]),
    t("broadband_networks", "Broadband Networks", Computing, 1, 2, "broadcast", "Always on, and nobody can use the telephone as an excuse.", &["packet_networks"], &[Output(Good::Services, 8), Nation(K::Research, 4)]),
    t("mobile_computing", "Mobile Computing", Computing, 2, 0, "device_mobile", "A computer in every pocket.", &["deep_submicron_chips", "broadband_networks"], &[Output(Good::Electronics, 7), Output(Good::Services, 5)]),
    t("cyber_defence", "Cyber Defence", Computing, 2, 1, "lock", "Locks for doors that cannot be seen.", &["electronic_government"], &[Nation(K::Covert, 15)]),
    t("cloud_platforms", "Cloud Platforms", Computing, 2, 2, "stack", "Other people's computers, by the hour.", &["broadband_networks"], &[Output(Good::Services, 10)]),
    t("extreme_lithography", "Extreme Lithography", Computing, 3, 0, "microscope", "Chips printed with light that air would swallow.", &["mobile_computing"], &[Output(Good::Electronics, 12)]),
    either(t("open_networks", "Open Networks", Computing, 3, 1, "chats", "Anyone may publish. Everyone does.", &["cyber_defence"], &[Output(Good::Services, 8), Nation(K::InfluenceGain, 12)]), "watched_networks"),
    t("machine_learning", "Machine Learning", Computing, 3, 2, "brain", "Show it a million examples and stop explaining.", &["cloud_platforms"], &[Nation(K::Research, 8), Output(Good::Services, 4)]),
    either(t("watched_networks", "Watched Networks", Computing, 4, 1, "eye", "The state reads every message and answers some of them.", &["cyber_defence"], &[Nation(K::Covert, 25), Nation(K::PublicMood, 1)]), "open_networks"),
    t("general_ai", "General Intelligence", Computing, 4, 2, "lightbulb", "It asks better questions than the committee.", &["machine_learning", "extreme_lithography"], &[Nation(K::Research, 15), Nation(K::Production, 4), Prestige(4)]),
    t("quantum_computing", "Quantum Computing", Computing, 5, 0, "atom", "Answers that take a universe the slow way.", &["extreme_lithography", "general_ai"], &[Output(Good::Pharma, 10), Output(Good::Chemicals, 10), Nation(K::Research, 10)]),
    // ---- Energy and environment
    t("combined_cycle", "Combined-Cycle Power", Energy, 0, 1, "engine", "Use the heat twice.", &[], &[Saves(Good::Gas, 5)]),
    t("horizontal_drilling", "Horizontal Drilling", Energy, 1, 0, "drop", "The well turns a corner and finds the rest of the field.", &[], &[Deposits(Good::Oil, 20), Deposits(Good::Gas, 20)]),
    t("clean_production", "Clean Production", Energy, 1, 1, "leaf", "Catch it in the chimney instead of the lungs.", &["combined_cycle"], &[Method(PlantMethod::Clean)]),
    t("wind_farms", "Wind Farms", Energy, 1, 2, "wind", "Free fuel, on windy days.", &["combined_cycle"], &[Saves(Good::Coal, 10), CleanAir(5)]),
    t("deepwater_fields", "Deepwater Fields", Energy, 2, 0, "anchor", "Platforms anchored where maps used to stop.", &["horizontal_drilling"], &[Deposits(Good::Oil, 30), Output(Good::Oil, 5)]),
    t("precision_farming", "Precision Farming", Energy, 2, 1, "tractor", "Every square metre gets exactly what it needs.", &["clean_production"], &[Output(Good::Grain, 9), Saves(Good::Chemicals, 5)]),
    t("cheap_solar", "Cheap Solar", Energy, 2, 2, "plant", "Panels cheaper than the roof under them.", &["wind_farms"], &[Saves(Good::Coal, 15), Saves(Good::Gas, 10), CleanAir(8)]),
    t("tight_rock_drilling", "Tight-Rock Drilling", Energy, 3, 0, "hammer", "Break the rock and the oil comes out. So does the argument.", &["deepwater_fields"], &[Deposits(Good::Oil, 50), Deposits(Good::Gas, 60), CleanAir(-8)]),
    t("electric_vehicles", "Electric Vehicles", Energy, 3, 1, "steering_wheel", "Quiet streets and worried oil ministers.", &["precision_farming", "industrial_robotics"], &[Output(Good::Vehicles, 9), Saves(Good::Oil, 15)]),
    t("grid_batteries", "Grid Batteries", Energy, 3, 2, "lightning", "Sunshine, kept for the evening.", &["cheap_solar"], &[Saves(Good::Gas, 15), Saves(Good::Coal, 15), CleanAir(8)]),
    either(t("advanced_reactors", "Advanced Reactors", Energy, 4, 0, "nuclear_plant", "Small, sealed and walk-away safe. One path; the other is hydrogen.", &["tight_rock_drilling", "grid_batteries"], &[Saves(Good::Coal, 25), Saves(Good::Gas, 15), Prestige(3)]), "green_hydrogen"),
    either(t("green_hydrogen", "Green Hydrogen", Energy, 4, 2, "waves", "Steel without coal. One path; the other is reactors.", &["grid_batteries"], &[Saves(Good::Oil, 10), Output(Good::Steel, 10), CleanAir(15)]), "advanced_reactors"),
    t("fusion_power", "Fusion Power", Energy, 5, 1, "fire", "A small star, on a budget.", &["electric_vehicles", "grid_batteries"], &[Saves(Good::Gas, 30), Saves(Good::Coal, 30), Saves(Good::Oil, 15), CleanAir(15), Prestige(10)]),
    // ---- Society and medicine
    t("modern_pharmacology", "Modern Pharmacology", Society, 0, 0, "pill", "Medicines tested before they are praised.", &[], &[Unlock(Good::Pharma)]),
    t("genome_mapping", "Genome Mapping", Society, 1, 0, "dna", "The whole instruction book, mostly unread.", &["modern_pharmacology"], &[Output(Good::Pharma, 8), Nation(K::Research, 2)]),
    t("universal_vaccination", "Universal Vaccination", Society, 1, 1, "first_aid", "Reach the last village.", &["modern_pharmacology"], &[Nation(K::PublicMood, 1), Nation(K::EnvoyEffect, 5)]),
    t("open_universities", "Open Universities", Society, 1, 2, "graduation", "Lectures without walls.", &[], &[Nation(K::Research, 8)]),
    t("targeted_therapies", "Targeted Therapies", Society, 2, 0, "crosshair", "Treat the illness, spare the patient.", &["genome_mapping"], &[Output(Good::Pharma, 10)]),
    t("telemedicine", "Telemedicine", Society, 2, 1, "medic", "The doctor will see you on Tuesday, on a screen.", &["universal_vaccination", "broadband_networks"], &[Nation(K::PublicMood, 1), Output(Good::Services, 4)]),
    t("lifelong_learning", "Lifelong Learning", Society, 2, 2, "book", "Nobody finishes school any more.", &["open_universities"], &[Nation(K::Production, 2), Nation(K::Research, 4)]),
    t("messenger_vaccines", "Messenger Vaccines", Society, 3, 0, "aid", "Design on Monday, trial on Friday.", &["targeted_therapies"], &[Output(Good::Pharma, 12), Nation(K::EnvoyEffect, 10)]),
    t("gene_editing", "Gene Editing", Society, 3, 1, "pen_nib", "Correct the spelling mistakes.", &["targeted_therapies", "telemedicine"], &[Output(Good::Grain, 10), Output(Good::Pharma, 6)]),
    t("care_robotics", "Care Robotics", Society, 4, 1, "hand_heart", "Help for a country growing older.", &["lifelong_learning", "industrial_robotics"], &[Nation(K::Production, 2), Nation(K::PublicMood, 1)]),
    t("regenerative_medicine", "Regenerative Medicine", Society, 5, 0, "heart", "Replacement parts, grown to order.", &["messenger_vaccines", "gene_editing"], &[Nation(K::PublicMood, 3), Nation(K::InfluenceGain, 12), Prestige(6)]),
    // ---- Defence
    t("guided_weapons", "Guided Weapons", Defence, 0, 1, "target", "One bomb where there used to be fifty.", &[], &[Output(Good::Arms, 4)]),
    t("networked_command", "Networked Command", Defence, 1, 0, "broadcast", "Everyone sees the same map.", &["guided_weapons"], &[Nation(K::Combat, 3)]),
    t("composite_armour", "Composite Armour", Defence, 1, 2, "shield", "Layers that argue with the shell.", &["guided_weapons"], &[Nation(K::Combat, 2), Nation(K::Procurement, 5)]),
    t("unmanned_aircraft", "Unmanned Aircraft", Defence, 2, 0, "drone", "The pilot goes home for dinner.", &["networked_command"], &[Nation(K::Combat, 4)]),
    t("missile_defence", "Missile Defence", Defence, 2, 2, "shield_chevron", "Hit a bullet with a bullet, most of the time.", &["composite_armour"], &[Nation(K::Combat, 3)]),
    either(t("professional_core", "Professional Core", Defence, 3, 0, "medal", "Few, superb and expensive. Closes the mass-reserve path.", &["unmanned_aircraft"], &[Nation(K::Combat, 6), Nation(K::Procurement, -5)]), "mass_reserve"),
    either(t("mass_reserve", "Mass Reserve", Defence, 3, 2, "users_four", "A whole nation on call. Closes the professional path.", &["missile_defence"], &[Nation(K::Procurement, 18), Nation(K::Combat, 2)]), "professional_core"),
    t("autonomous_swarms", "Autonomous Swarms", Defence, 4, 1, "drone", "A thousand cheap decisions a second.", &["unmanned_aircraft", "machine_learning"], &[Nation(K::Combat, 6), Output(Good::Arms, 8)]),
    t("orbital_warning", "Orbital Early Warning", Defence, 5, 1, "rocket_launch", "Nothing moves unseen.", &["autonomous_swarms", "missile_defence"], &[Nation(K::Combat, 5), Nation(K::InfluenceGain, 10), Prestige(5)]),
];
