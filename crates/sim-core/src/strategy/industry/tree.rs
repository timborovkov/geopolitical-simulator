//! The technology tree: eleven branches over six eras, 2000 to the 2040s.
//!
//! Every entry is an AUTHORED GAME VALUE; see `techs.rs`.
use super::*;
use EffectKind as K;
use Statute as S;
use TechBranch::{
    AirSea, Computing, Energy, Food, Industry, Land, Medicine, Society, Space, Strategic, Transport,
};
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
        bond: None,
        effects,
    }
}
const fn either(mut tech: Tech, other: &'static str) -> Tech {
    tech.excludes = Some(other);
    tech
}
const fn law(mut tech: Tech, laws: &'static [Statute], kind: K, amount: i32) -> Tech {
    tech.bond = Some(Bond {
        climate: Climate::Laws(laws),
        effect: (kind, amount),
    });
    tech
}
const fn unelected(mut tech: Tech, kind: K, amount: i32) -> Tech {
    tech.bond = Some(Bond {
        climate: Climate::Elected(false),
        effect: (kind, amount),
    });
    tech
}
#[rustfmt::skip]
pub static TECHS: [Tech; 131] = [
    // ---- Industry
    t("precision_engineering", "Precision Engineering", Industry, 0, 1, "wrench", "Parts that fit the first time.", &[], &[Unlock(Good::Vehicles)]),
    t("lean_production", "Lean Production", Industry, 1, 0, "car", "Stop the line when something is wrong. Nothing waits in a warehouse.", &["precision_engineering"], &[Output(Good::Vehicles, 4), Output(Good::Machinery, 3)]),
    t("computer_aided_design", "Computer-Aided Design", Industry, 1, 1, "pen_nib", "The model breaks on the screen, so the bridge does not.", &["precision_engineering", "microelectronics"], &[Output(Good::Machinery, 3), BuildSpeed(3)]),
    t("advanced_alloys", "Advanced Alloys", Industry, 1, 2, "stack", "Lighter, stronger, and somebody has the recipe.", &["precision_engineering"], &[Output(Good::Steel, 5), Output(Good::Metals, 4)]),
    t("industrial_robotics", "Industrial Robotics", Industry, 2, 0, "robot", "Arms that never tire and never strike.", &["lean_production", "microelectronics"], &[Method(PlantMethod::Automated)]),
    law(t("planned_production", "Planning Software", Industry, 2, 1, "sliders_horizontal", "The plan is now a spreadsheet, and for once it adds up.", &["computer_aided_design"], &[Nation(K::Production, 1), Output(Good::Machinery, 2)]), &[S::CommandEconomy, S::GuidedMarket], K::Production, 2),
    t("specialty_chemicals", "Specialty Chemicals", Industry, 2, 2, "flask", "Small batches, large margins.", &["advanced_alloys"], &[Output(Good::Chemicals, 7)]),
    t("printed_parts", "Printed Parts", Industry, 3, 0, "cube", "Send the drawing, not the component.", &["industrial_robotics"], &[Output(Good::Machinery, 6), Output(Good::Arms, 4)]),
    t("modular_construction", "Modular Construction", Industry, 3, 1, "lego", "Factories arrive on lorries and bolt together.", &["planned_production", "supply_networks"], &[BuildSpeed(9), Crew]),
    t("circular_materials", "Circular Materials", Industry, 3, 2, "swap", "Yesterday's cars are tomorrow's beams.", &["specialty_chemicals"], &[Saves(Good::Metals, 15), CleanAir(6)]),
    t("autonomous_factories", "Autonomous Factories", Industry, 4, 0, "gear_six", "The night shift has no people on it. Nor has the day shift.", &["printed_parts", "machine_learning"], &[Method(PlantMethod::Smart)]),
    t("digital_twins", "Digital Twins", Industry, 4, 1, "squares_four", "Every plant has a double that is allowed to explode.", &["modular_construction", "cloud_platforms"], &[Nation(K::Production, 2), BuildSpeed(4)]),
    t("nanomaterials", "Nanomaterials", Industry, 4, 2, "hexagon", "Matter arranged to order.", &["circular_materials"], &[Output(Good::Chemicals, 7), Output(Good::Electronics, 5)]),
    t("molecular_assembly", "Molecular Assembly", Industry, 5, 1, "atom", "Making things from the bottom up.", &["autonomous_factories", "nanomaterials"], &[Nation(K::Production, 5), Prestige(4)]),
    // ---- Transport
    t("trunk_routes", "Trunk Roads and Railways", Transport, 0, 1, "path", "The map finally matches the ground.", &[], &[BuildSpeed(2)]),
    t("container_logistics", "Container Logistics", Transport, 1, 0, "package", "One steel box, every port, no unpacking.", &["trunk_routes", "precision_engineering"], &[Nation(K::Production, 1), Freight(10)]),
    either(t("high_speed_rail", "High-Speed Rail", Transport, 1, 1, "train", "City to city before the coffee cools. Closes the motorway path.", &["trunk_routes"], &[Nation(K::Production, 1), Saves(Good::Oil, 5), CleanAir(3)]), "smart_motorways"),
    either(t("smart_motorways", "Smart Motorways", Transport, 1, 2, "steering_wheel", "The signs know about the jam. They caused it. Closes the rail path.", &["trunk_routes"], &[Nation(K::Production, 1), Output(Good::Vehicles, 5)]), "high_speed_rail"),
    law(t("supply_networks", "Global Supply Networks", Transport, 2, 0, "globe", "Forty suppliers in nineteen countries, one delivery date.", &["container_logistics"], &[Nation(K::Production, 2), Freight(8)]), &[S::OpenTrade], K::Production, 1),
    t("low_cost_aviation", "Low-Cost Aviation", Transport, 2, 2, "airplane", "The seat costs nine euros. The sandwich costs eleven.", &["trunk_routes", "packet_networks"], &[Output(Good::Consumer, 3), Nation(K::InfluenceGain, 3)]),
    t("automated_ports", "Automated Ports", Transport, 3, 0, "anchor", "Cranes that work in fog and never miss a tide.", &["supply_networks", "industrial_robotics"], &[Freight(12), Output(Good::Consumer, 2)]),
    t("electric_vehicles", "Electric Vehicles", Transport, 3, 1, "car", "Quiet streets and worried oil ministers.", &["industrial_robotics", "wind_farms"], &[Output(Good::Vehicles, 6), Saves(Good::Oil, 10)]),
    t("self_driving_freight", "Self-Driving Freight", Transport, 4, 1, "truck", "The driver is a subscription.", &["electric_vehicles", "machine_learning"], &[Nation(K::Production, 1), Output(Good::Services, 3)]),
    t("vacuum_lines", "Vacuum Lines", Transport, 5, 1, "rocket", "A train, minus the air. The windows were a cost saving.", &["self_driving_freight", "nanomaterials"], &[Nation(K::Production, 2), Saves(Good::Oil, 8), Prestige(3)]),
    // ---- Computing
    t("microelectronics", "Microelectronics", Computing, 0, 0, "cpu", "The first clean room in the country.", &[], &[Unlock(Good::Electronics)]),
    t("packet_networks", "Packet Networks", Computing, 0, 2, "wifi_high", "Computers that talk to each other.", &[], &[Unlock(Good::Services)]),
    t("deep_submicron_chips", "Deep Submicron Chips", Computing, 1, 0, "circuitry", "Twice the logic on the same sliver of sand.", &["microelectronics"], &[Output(Good::Electronics, 5)]),
    law(t("electronic_government", "Electronic Government", Computing, 1, 1, "bank", "The form is online. So is the queue.", &["packet_networks"], &[Nation(K::Income, 4), Nation(K::PublicMood, 1)]), &[S::ConsumptionTax, S::ProgressiveTax], K::Income, 2),
    t("broadband_networks", "Broadband Networks", Computing, 1, 2, "broadcast", "Always on, and nobody can use the telephone as an excuse.", &["packet_networks"], &[Output(Good::Services, 5), Nation(K::Research, 2)]),
    t("many_core_processors", "Many-Core Processors", Computing, 2, 0, "cpu", "It cannot think faster, so it thinks eight things at once.", &["deep_submicron_chips"], &[Output(Good::Electronics, 4), Nation(K::Research, 1)]),
    t("mobile_computing", "Mobile Computing", Computing, 2, 1, "device_mobile", "A computer in every pocket.", &["deep_submicron_chips", "broadband_networks"], &[Output(Good::Electronics, 4), Output(Good::Services, 3)]),
    t("cloud_platforms", "Cloud Platforms", Computing, 2, 2, "stack", "Other people's computers, by the hour.", &["broadband_networks"], &[Output(Good::Services, 6)]),
    t("extreme_lithography", "Extreme Lithography", Computing, 3, 0, "microscope", "Chips printed with light that air would swallow.", &["many_core_processors"], &[Output(Good::Electronics, 8)]),
    law(either(t("open_networks", "Open Networks", Computing, 3, 1, "chats", "Anyone may publish. Everyone does. Closes watched networks.", &["cyber_defence", "mobile_computing"], &[Output(Good::Services, 5), Nation(K::InfluenceGain, 8)]), "watched_networks"), &[S::FreePress, S::OpenRecords], K::InfluenceGain, 5),
    t("machine_learning", "Machine Learning", Computing, 3, 2, "brain", "Show it a million examples and stop explaining.", &["cloud_platforms"], &[Nation(K::Research, 5), Output(Good::Services, 2)]),
    law(either(t("watched_networks", "Watched Networks", Computing, 3, 3, "eye", "The state reads every message and answers some of them. Closes open networks.", &["cyber_defence", "mobile_computing"], &[Nation(K::Covert, 16), Nation(K::PublicMood, 1)]), "open_networks"), &[S::StatePress, S::LicensedPress, S::SecretPolice], K::Income, 3),
    t("digital_money", "State Digital Money", Computing, 4, 1, "coins", "Cash that remembers where it has been.", &["electronic_government", "cloud_platforms"], &[Nation(K::Income, 2), Nation(K::Covert, 3)]),
    t("general_ai", "General Intelligence", Computing, 4, 2, "lightbulb", "It asks better questions than the committee.", &["machine_learning", "extreme_lithography"], &[Nation(K::Research, 8), Nation(K::Production, 3), Prestige(3)]),
    t("quantum_computing", "Quantum Computing", Computing, 5, 1, "atom", "Answers that take a universe the slow way.", &["extreme_lithography", "general_ai"], &[Output(Good::Pharma, 6), Output(Good::Chemicals, 6), Nation(K::Research, 5)]),
    // ---- Energy
    t("combined_cycle", "Combined-Cycle Power", Energy, 0, 1, "engine", "Use the heat twice.", &[], &[Saves(Good::Gas, 5)]),
    t("horizontal_drilling", "Horizontal Drilling", Energy, 1, 0, "drop", "The well turns a corner and finds the rest of the field.", &[], &[Deposits(Good::Oil, 20), Deposits(Good::Gas, 20)]),
    t("clean_production", "Clean Production", Energy, 1, 1, "leaf", "Catch it in the chimney instead of the lungs.", &["combined_cycle"], &[Method(PlantMethod::Clean)]),
    t("wind_farms", "Wind Farms", Energy, 1, 2, "wind", "Free fuel, on windy days.", &["combined_cycle"], &[Saves(Good::Coal, 8), CleanAir(4)]),
    t("deepwater_fields", "Deepwater Fields", Energy, 2, 0, "drop", "Platforms anchored where maps used to stop.", &["horizontal_drilling"], &[Deposits(Good::Oil, 30), Output(Good::Oil, 4)]),
    t("smart_grids", "Smart Grids", Energy, 2, 1, "graph", "The kettle asks before it boils.", &["combined_cycle", "packet_networks"], &[Saves(Good::Gas, 5), Saves(Good::Coal, 5)]),
    law(t("cheap_solar", "Cheap Solar", Energy, 2, 2, "plant", "Panels cheaper than the roof under them.", &["wind_farms"], &[Saves(Good::Coal, 9), Saves(Good::Gas, 6), CleanAir(5)]), &[S::GreenTransition, S::CleanAir], K::PublicMood, 1),
    law(t("tight_rock_drilling", "Tight-Rock Drilling", Energy, 3, 0, "hammer", "Break the rock and the oil comes out. So does the argument.", &["deepwater_fields"], &[Deposits(Good::Oil, 50), Deposits(Good::Gas, 60), CleanAir(-8)]), &[S::ExtractFirst, S::EnergyIndependence], K::Income, 3),
    t("carbon_capture", "Carbon Capture", Energy, 3, 1, "arrow_down", "Put it back where it came from.", &["clean_production", "smart_grids"], &[CleanAir(12), Output(Good::Oil, 3)]),
    t("grid_batteries", "Grid Batteries", Energy, 3, 2, "lightning", "Sunshine, kept for the evening.", &["cheap_solar", "smart_grids"], &[Saves(Good::Gas, 10), Saves(Good::Coal, 9), CleanAir(5)]),
    either(t("advanced_reactors", "Advanced Reactors", Energy, 4, 0, "nuclear_plant", "Small, sealed and walk-away safe. One path; the other is hydrogen.", &["carbon_capture", "grid_batteries"], &[Saves(Good::Coal, 20), Saves(Good::Gas, 12), Prestige(2)]), "green_hydrogen"),
    t("deep_geothermal", "Deep Geothermal", Energy, 4, 1, "fire", "Every country has a volcano, if it digs far enough.", &["tight_rock_drilling"], &[Saves(Good::Gas, 8), Saves(Good::Coal, 8)]),
    either(t("green_hydrogen", "Green Hydrogen", Energy, 4, 2, "waves", "Steel without coal. One path; the other is reactors.", &["grid_batteries"], &[Saves(Good::Oil, 8), Output(Good::Steel, 8), CleanAir(12)]), "advanced_reactors"),
    t("fusion_power", "Fusion Power", Energy, 5, 1, "atom", "A small star, on a budget.", &["grid_batteries", "nanomaterials"], &[Saves(Good::Gas, 22), Saves(Good::Coal, 22), Saves(Good::Oil, 10), CleanAir(12), Prestige(7)]),
    // ---- Farming
    t("high_yield_seeds", "High-Yield Seeds", Food, 0, 1, "grains", "Shorter stalks, heavier ears.", &[], &[Output(Good::Grain, 2)]),
    t("drip_irrigation", "Drip Irrigation", Food, 1, 0, "drop", "The desert gets exactly one glass at a time.", &["high_yield_seeds"], &[Output(Good::Grain, 3), Saves(Good::Chemicals, 2)]),
    t("cold_chains", "Cold Chains", Food, 1, 2, "truck", "Fish that has seen three countries and never felt the sun.", &["high_yield_seeds", "trunk_routes"], &[Saves(Good::Grain, 3), Output(Good::Consumer, 2)]),
    t("precision_farming", "Precision Farming", Food, 2, 0, "tractor", "Every square metre gets exactly what it needs.", &["drip_irrigation", "packet_networks"], &[Output(Good::Grain, 4), Saves(Good::Chemicals, 3)]),
    t("food_traceability", "Farm-to-Fork Records", Food, 2, 2, "scroll", "The egg has a serial number and a date of birth.", &["cold_chains"], &[Output(Good::Consumer, 2), Nation(K::EnvoyEffect, 3)]),
    either(t("engineered_crops", "Engineered Crops", Food, 3, 0, "dna", "Drought cannot kill it. Neither can the neighbours. Closes the ecological path.", &["precision_farming", "genome_mapping"], &[Output(Good::Grain, 7), Nation(K::EnvoyEffect, -2)]), "ecological_farming"),
    law(either(t("ecological_farming", "Ecological Farming", Food, 3, 2, "tree", "Fewer sprays and more hedges. Closes the engineered path.", &["precision_farming", "food_traceability"], &[Output(Good::Grain, 3), Saves(Good::Chemicals, 8), CleanAir(4)]), "engineered_crops"), &[S::CleanAir, S::GreenTransition], K::PublicMood, 1),
    t("vertical_farms", "Vertical Farms", Food, 4, 1, "buildings", "Lettuce on the fourteenth floor, with a view.", &["precision_farming", "cheap_solar"], &[Output(Good::Grain, 3), Saves(Good::Oil, 2)]),
    t("cultured_protein", "Cultured Protein", Food, 4, 2, "flask", "A steak that never had a name.", &["food_traceability", "gene_editing"], &[Saves(Good::Grain, 8), CleanAir(3)]),
    t("climate_proof_harvests", "Climate-Proof Harvests", Food, 5, 1, "shield", "The weather forecast is no longer the front page.", &["vertical_farms", "gene_editing"], &[Output(Good::Grain, 5), Nation(K::InfluenceGain, 5)]),
    // ---- Medicine
    t("modern_pharmacology", "Modern Pharmacology", Medicine, 0, 1, "pill", "Medicines tested before they are praised.", &[], &[Unlock(Good::Pharma)]),
    t("genome_mapping", "Genome Mapping", Medicine, 1, 0, "dna", "The whole instruction book, mostly unread.", &["modern_pharmacology"], &[Output(Good::Pharma, 5), Nation(K::Research, 1)]),
    law(t("universal_vaccination", "Universal Vaccination", Medicine, 1, 1, "first_aid", "Reach the last village.", &["modern_pharmacology"], &[Nation(K::PublicMood, 1), Nation(K::EnvoyEffect, 3)]), &[S::UniversalCare, S::SocialInsurance], K::EnvoyEffect, 3),
    t("medical_imaging", "Medical Imaging", Medicine, 1, 2, "search", "Look inside first, cut later.", &["modern_pharmacology", "microelectronics"], &[Output(Good::Pharma, 3), Output(Good::Electronics, 2)]),
    t("targeted_therapies", "Targeted Therapies", Medicine, 2, 0, "crosshair", "Treat the illness, spare the patient.", &["genome_mapping"], &[Output(Good::Pharma, 6)]),
    t("telemedicine", "Telemedicine", Medicine, 2, 1, "medic", "The doctor will see you on Tuesday, on a screen.", &["universal_vaccination", "broadband_networks"], &[Nation(K::PublicMood, 1), Output(Good::Services, 2)]),
    t("messenger_vaccines", "Messenger Vaccines", Medicine, 3, 0, "aid", "Design on Monday, trial on Friday.", &["targeted_therapies"], &[Output(Good::Pharma, 8), Nation(K::EnvoyEffect, 5)]),
    t("gene_editing", "Gene Editing", Medicine, 3, 1, "pen_nib", "Correct the spelling mistakes.", &["targeted_therapies", "telemedicine"], &[Output(Good::Pharma, 5), Output(Good::Grain, 3)]),
    either(t("personal_medicine", "Personal Medicine", Medicine, 4, 0, "user", "One patient, one pill, one invoice. Closes the prevention path.", &["messenger_vaccines", "machine_learning"], &[Output(Good::Pharma, 10), Output(Good::Services, 3)]), "prevention_first"),
    law(t("care_robotics", "Care Robotics", Medicine, 4, 1, "hand_heart", "Help for a country growing older.", &["telemedicine", "industrial_robotics"], &[Nation(K::Production, 1), Nation(K::PublicMood, 1)]), &[S::ClosedBorders, S::GuestWorkers], K::Production, 1),
    law(either(t("prevention_first", "Prevention First", Medicine, 4, 2, "heart", "The cheapest patient is the one who never comes. Closes the personal path.", &["telemedicine", "medical_imaging"], &[Nation(K::PublicMood, 1), Nation(K::Production, 1)]), "personal_medicine"), &[S::UniversalCare, S::SocialInsurance], K::Production, 1),
    t("regenerative_medicine", "Regenerative Medicine", Medicine, 5, 0, "heart", "Replacement parts, grown to order.", &["messenger_vaccines", "gene_editing"], &[Nation(K::PublicMood, 2), Nation(K::InfluenceGain, 7), Prestige(4)]),
    t("neural_interfaces", "Neural Interfaces", Medicine, 5, 2, "brain", "Think of a word. No, not that one.", &["care_robotics", "general_ai"], &[Nation(K::Research, 4), Output(Good::Pharma, 3)]),
    // ---- Society
    t("mass_schooling", "Mass Schooling", Society, 0, 1, "student", "Everyone reads. Some regret it.", &[], &[Learning(4)]),
    law(t("open_universities", "Open Universities", Society, 1, 0, "graduation", "Lectures without walls.", &["mass_schooling"], &[Nation(K::Research, 5)]), &[S::OpenUniversities], K::Research, 3),
    unelected(t("academy_cities", "Academy Cities", Society, 1, 2, "castle_turret", "Ten thousand scientists, one bus stop, no visitors.", &["mass_schooling"], &[Nation(K::Research, 3), Secrecy(10)]), K::Research, 4),
    t("lifelong_learning", "Lifelong Learning", Society, 2, 0, "book", "Nobody finishes school any more.", &["open_universities"], &[Nation(K::Production, 1), Nation(K::Research, 2)]),
    t("research_parks", "Research Parks", Society, 2, 1, "buildings", "A pond, a cafe and nine hundred patents.", &["mass_schooling", "broadband_networks"], &[Team]),
    law(t("skills_register", "National Skills Register", Society, 2, 2, "list", "The state knows a welder when it needs one.", &["academy_cities", "electronic_government"], &[Nation(K::Production, 1), Learning(3)]), &[S::OfficialUnions, S::BoardSeats, S::CommandEconomy], K::Production, 1),
    t("social_statistics", "Live Statistics", Society, 3, 0, "chart", "The government learns what everybody else already knew.", &["lifelong_learning", "electronic_government"], &[Nation(K::Income, 2), Nation(K::PublicMood, 1)]),
    t("machine_translation", "Machine Translation", Society, 3, 2, "chats", "Every insult understood at last.", &["cloud_platforms", "skills_register"], &[Nation(K::EnvoyEffect, 5), Learning(5)]),
    t("personal_tutors", "Personal Tutors", Society, 4, 1, "lightbulb", "Patient, polite and awake at midnight.", &["lifelong_learning", "machine_learning"], &[Nation(K::Research, 5), Learning(3)]),
    t("long_range_institutions", "Long-Range Institutions", Society, 5, 1, "hourglass", "A ministry for people who are not born yet. They never complain.", &["personal_tutors", "social_statistics"], &[Nation(K::InfluenceGain, 6), Nation(K::Research, 3), Nation(K::PublicMood, 1)]),
    // ---- Space
    t("sounding_rockets", "Sounding Rockets", Space, 0, 1, "rocket", "Up, a measurement, down. Mostly in that order.", &[], &[Prestige(1), Output(Good::Arms, 1)]),
    t("satellite_imaging", "Satellite Imaging", Space, 1, 0, "map", "Your neighbour's garden, updated weekly.", &["sounding_rockets", "microelectronics"], &[Nation(K::Covert, 4), Spying(5)]),
    t("communications_satellites", "Communications Satellites", Space, 1, 2, "broadcast", "The match, live, from the other side of the planet.", &["sounding_rockets", "packet_networks"], &[Output(Good::Services, 2), Nation(K::InfluenceGain, 2)]),
    t("satellite_navigation", "Satellite Navigation", Space, 2, 1, "compass", "Turn around when possible.", &["satellite_imaging", "communications_satellites"], &[Nation(K::Production, 1), Freight(4)]),
    law(either(t("reusable_rockets", "Reusable Rockets", Space, 3, 0, "rocket_launch", "It comes back and lands on its feet. Closes the state giants.", &["satellite_navigation", "industrial_robotics"], &[Output(Good::Services, 4), Nation(K::Research, 2)]), "heavy_lift"), &[S::FreeMarket, S::SocialMarket], K::Research, 2),
    t("earth_observation", "Earth Observation", Space, 3, 1, "globe", "Ore, wheat and tanks all look different in infrared.", &["satellite_imaging", "cloud_platforms"], &[Deposits(Good::Metals, 20), Nation(K::EnvoyEffect, 3)]),
    law(either(t("heavy_lift", "Heavy-Lift Rockets", Space, 3, 2, "rocket", "One rocket, one flag, one very large bang. Closes reusable rockets.", &["satellite_navigation", "advanced_alloys"], &[Nation(K::InfluenceGain, 6), Output(Good::Arms, 4), Prestige(4)]), "reusable_rockets"), &[S::CommandEconomy, S::GuidedMarket], K::InfluenceGain, 4),
    t("satellite_swarms", "Satellite Swarms", Space, 4, 0, "dots_three_outline", "Astronomers have lodged a complaint.", &["satellite_navigation", "mobile_computing"], &[Output(Good::Services, 3), Nation(K::Combat, 1)]),
    t("orbital_workshops", "Orbital Workshops", Space, 4, 2, "wrench", "Perfect crystals, terrible commute.", &["satellite_navigation", "industrial_robotics"], &[Output(Good::Electronics, 4), Output(Good::Pharma, 3)]),
    t("asteroid_prospecting", "Asteroid Prospecting", Space, 5, 0, "mountains", "The claim form asks for the nearest post office.", &["orbital_workshops", "autonomous_factories"], &[Deposits(Good::Metals, 30), Prestige(4)]),
    t("orbital_solar", "Orbital Solar Power", Space, 5, 2, "lightning", "Noon, all day, every day.", &["orbital_workshops", "grid_batteries"], &[Saves(Good::Coal, 8), Saves(Good::Gas, 8), Prestige(3)]),
    // ---- Land forces
    t("combined_arms", "Combined Arms", Land, 0, 1, "jeep", "Tanks, guns and radios that have met before.", &[], &[Force(Branch::Army, 2)]),
    t("composite_armour", "Composite Armour", Land, 1, 0, "shield", "Layers that argue with the shell.", &["combined_arms"], &[Force(Branch::Army, 2), Nation(K::Procurement, 3)]),
    t("networked_command", "Networked Command", Land, 1, 1, "broadcast", "Everyone sees the same map.", &["combined_arms", "packet_networks"], &[Nation(K::Combat, 2)]),
    t("night_vision", "Night Vision", Land, 1, 2, "eye", "The dark changes sides.", &["combined_arms", "microelectronics"], &[Force(Branch::Army, 2)]),
    t("precision_artillery", "Precision Artillery", Land, 2, 0, "crosshair", "One shell where there used to be fifty.", &["composite_armour", "guided_weapons"], &[Force(Branch::Army, 3)]),
    law(either(t("professional_core", "Professional Core", Land, 3, 0, "medal", "Few, superb and expensive. Closes the mass-reserve path.", &["networked_command", "precision_artillery"], &[Nation(K::Combat, 4), Nation(K::Procurement, -5)]), "mass_reserve"), &[S::VolunteerArmy], K::Combat, 1),
    t("drone_nets", "Drone Nets", Land, 3, 1, "prohibit", "A fishing net, a shotgun and a very fast computer.", &["unmanned_aircraft", "night_vision"], &[Force(Branch::Army, 3)]),
    law(either(t("mass_reserve", "Mass Reserve", Land, 3, 2, "users_four", "A whole nation on call. Closes the professional path.", &["networked_command", "night_vision"], &[Nation(K::Procurement, 14), Force(Branch::Army, 3)]), "professional_core"), &[S::NationalService, S::SelectiveService, S::PoliticalArmy], K::Combat, 1),
    t("robotic_ground_units", "Robotic Ground Units", Land, 4, 1, "robot", "It carries the pack, the gun and the blame.", &["drone_nets", "machine_learning"], &[Force(Branch::Army, 4), Output(Good::Arms, 3)]),
    t("sensor_frontiers", "Sensor Frontiers", Land, 5, 1, "barricade", "Even the foxes are on file.", &["robotic_ground_units", "satellite_swarms"], &[Force(Branch::Army, 5), Nation(K::Covert, 3)]),
    // ---- Air and sea
    t("guided_weapons", "Guided Weapons", AirSea, 0, 0, "target", "It goes where it is told, unlike the budget.", &[], &[Output(Good::Arms, 3)]),
    t("radar_networks", "Radar Networks", AirSea, 0, 2, "gauge", "A green line goes round and everyone breathes out.", &[], &[Force(Branch::Air, 1), Force(Branch::Navy, 1)]),
    t("stealth_aircraft", "Stealth Aircraft", AirSea, 1, 0, "airplane", "Costs more than the airfield and is harder to find.", &["guided_weapons", "radar_networks"], &[Force(Branch::Air, 3)]),
    t("strategic_lift", "Strategic Lift", AirSea, 1, 1, "parachute", "A brigade, its lorries and its kitchen, by Thursday.", &["trunk_routes", "radar_networks"], &[Nation(K::Procurement, 3), Force(Branch::Air, 1)]),
    t("missile_ships", "Missile Ships", AirSea, 1, 2, "boat", "Small hull, long arm.", &["guided_weapons", "radar_networks"], &[Force(Branch::Navy, 4)]),
    t("unmanned_aircraft", "Unmanned Aircraft", AirSea, 2, 0, "drone", "The pilot goes home for dinner.", &["networked_command", "radar_networks"], &[Force(Branch::Air, 4)]),
    t("loyal_wingmen", "Loyal Wingmen", AirSea, 3, 0, "airplane", "They follow you anywhere, and first.", &["unmanned_aircraft", "stealth_aircraft"], &[Force(Branch::Air, 5)]),
    either(t("carrier_groups", "Carrier Groups", AirSea, 3, 1, "anchor", "Five acres of national territory, going where you like. Closes silent submarines.", &["missile_ships", "strategic_lift"], &[Force(Branch::Navy, 5), Nation(K::InfluenceGain, 5), Nation(K::Procurement, -3)]), "silent_submarines"),
    either(t("silent_submarines", "Silent Submarines", AirSea, 3, 2, "waves", "Nobody is there. Ask anybody. Closes carrier groups.", &["missile_ships", "specialty_chemicals"], &[Force(Branch::Navy, 8), Nation(K::Covert, 4)]), "carrier_groups"),
    t("autonomous_swarms", "Autonomous Swarms", AirSea, 4, 0, "drone", "A thousand cheap decisions a second.", &["unmanned_aircraft", "machine_learning"], &[Nation(K::Combat, 2), Output(Good::Arms, 4)]),
    t("hypersonic_weapons", "Hypersonic Weapons", AirSea, 4, 2, "rocket", "The warning arrives afterwards.", &["missile_ships", "advanced_alloys"], &[Force(Branch::Navy, 4), Force(Branch::Air, 2)]),
    t("directed_energy", "Directed Energy", AirSea, 5, 1, "lightning", "Ammunition is now an electricity bill.", &["hypersonic_weapons", "grid_batteries"], &[Force(Branch::Air, 4), Force(Branch::Navy, 5)]),
    // ---- Strategic
    t("signals_intelligence", "Signals Intelligence", Strategic, 0, 1, "ear", "Somebody is listening, and taking notes.", &[], &[Spying(5)]),
    t("strong_encryption", "Strong Encryption", Strategic, 1, 0, "key", "Only you can read it. You have lost the key.", &["signals_intelligence", "packet_networks"], &[Secrecy(10), Nation(K::Covert, 3)]),
    t("early_warning_radar", "Early-Warning Radar", Strategic, 1, 2, "binoculars", "Eleven minutes is a long time if you use it well.", &["signals_intelligence", "radar_networks"], &[Nation(K::Combat, 1)]),
    t("cyber_defence", "Cyber Defence", Strategic, 2, 0, "lock", "Locks for doors that cannot be seen.", &["strong_encryption", "electronic_government"], &[Nation(K::Covert, 8), Secrecy(10)]),
    t("open_sources", "Open-Source Intelligence", Strategic, 2, 1, "newspaper", "The secret was on a holiday photograph.", &["signals_intelligence", "broadband_networks"], &[Nation(K::Covert, 3), Nation(K::EnvoyEffect, 2)]),
    t("missile_defence", "Missile Defence", Strategic, 2, 2, "shield_chevron", "Hit a bullet with a bullet, most of the time.", &["early_warning_radar", "guided_weapons"], &[Nation(K::Combat, 2)]),
    either(t("offensive_cyber", "Offensive Cyber Units", Strategic, 3, 0, "bomb", "Their printers have all begun to print. Closes the hardened state.", &["cyber_defence"], &[Nation(K::Covert, 8), Spying(25)]), "hardened_state"),
    either(t("hardened_state", "Hardened State", Strategic, 3, 1, "castle_turret", "Every ministry assumes it has been read. Closes offensive units.", &["cyber_defence"], &[Secrecy(30), Nation(K::Covert, 6), Output(Good::Services, 3)]), "offensive_cyber"),
    t("virtual_test_range", "Virtual Test Range", Strategic, 3, 2, "television", "A thousand launches and not one angry fisherman.", &["missile_defence", "many_core_processors"], &[Nation(K::Procurement, 3), Output(Good::Arms, 3)]),
    t("truth_forensics", "Truth Forensics", Strategic, 4, 1, "fingerprint", "Proof that the video is false, two days too late.", &["cyber_defence", "machine_learning"], &[Nation(K::Covert, 5), Nation(K::PublicMood, 1)]),
    t("quantum_keys", "Quantum Keys", Strategic, 5, 0, "key", "Reading the letter burns it.", &["cyber_defence", "extreme_lithography"], &[Secrecy(20), Nation(K::Covert, 6)]),
    t("orbital_warning", "Orbital Early Warning", Strategic, 5, 2, "binoculars", "Nothing moves unseen.", &["missile_defence", "satellite_swarms"], &[Nation(K::Combat, 3), Nation(K::InfluenceGain, 6), Prestige(4)]),
];
