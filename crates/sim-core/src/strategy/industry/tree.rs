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
    t("precision_engineering", "Precision Engineering", Industry, 0, 1, "wrench", "Tight tolerances and standardised metrology enable complex mechanical assemblies at scale.", &[], &[Unlock(Good::Vehicles)]),
    t("lean_production", "Lean Production", Industry, 1, 0, "car", "Just-in-time inventory and continuous quality control cut factory waste and boost throughput.", &["precision_engineering"], &[Output(Good::Vehicles, 4), Output(Good::Machinery, 3)]),
    t("computer_aided_design", "Computer-Aided Design", Industry, 1, 1, "pen_nib", "Digital simulation and 3D modelling compress prototyping cycles across civil and heavy engineering.", &["precision_engineering", "microelectronics"], &[Output(Good::Machinery, 3), BuildSpeed(3)]),
    t("advanced_alloys", "Advanced Alloys", Industry, 1, 2, "stack", "High-strength composites and specialty steels improve durability for aerospace, energy, and heavy industry.", &["precision_engineering"], &[Output(Good::Steel, 5), Output(Good::Metals, 4)]),
    t("industrial_robotics", "Industrial Robotics", Industry, 2, 0, "robot", "Programmable assembly lines automate repetitive welding, painting, and precision machining.", &["lean_production", "microelectronics"], &[Method(PlantMethod::Automated)]),
    law(t("planned_production", "Planning Software", Industry, 2, 1, "sliders_horizontal", "Enterprise resource planning synchronises raw materials, factory schedules, and national supply chains.", &["computer_aided_design"], &[Nation(K::Production, 1), Output(Good::Machinery, 2)]), &[S::CommandEconomy, S::GuidedMarket], K::Production, 2),
    t("specialty_chemicals", "Specialty Chemicals", Industry, 2, 2, "flask", "High-value polymers, catalysts, and industrial reagents expand export margins in chemical manufacturing.", &["advanced_alloys"], &[Output(Good::Chemicals, 7)]),
    t("printed_parts", "Printed Parts", Industry, 3, 0, "cube", "Industrial additive manufacturing produces complex metal and polymer components on demand.", &["industrial_robotics"], &[Output(Good::Machinery, 6), Output(Good::Arms, 4)]),
    t("modular_construction", "Modular Construction", Industry, 3, 1, "lego", "Prefabricated structural modules accelerate industrial plant and infrastructure build-outs.", &["planned_production", "supply_networks"], &[BuildSpeed(9), Crew]),
    t("circular_materials", "Circular Materials", Industry, 3, 2, "swap", "Closed-loop industrial recycling recovers strategic metals and lowers raw-material import dependence.", &["specialty_chemicals"], &[Saves(Good::Metals, 15), CleanAir(6)]),
    t("autonomous_factories", "Autonomous Factories", Industry, 4, 0, "gear_six", "Lights-out manufacturing integrates machine vision and adaptive robotics for round-the-clock output.", &["printed_parts", "machine_learning"], &[Method(PlantMethod::Smart)]),
    t("digital_twins", "Digital Twins", Industry, 4, 1, "squares_four", "Real-time virtual replicas of plants and grids optimise maintenance and prevent costly downtime.", &["modular_construction", "cloud_platforms"], &[Nation(K::Production, 2), BuildSpeed(4)]),
    t("nanomaterials", "Nanomaterials", Industry, 4, 2, "hexagon", "Engineered nanostructures unlock breakthroughs in semiconductors, coatings, and industrial catalysis.", &["circular_materials"], &[Output(Good::Chemicals, 7), Output(Good::Electronics, 5)]),
    t("molecular_assembly", "Molecular Assembly", Industry, 5, 1, "atom", "Atomically precise fabrication transforms high-end manufacturing and materials engineering.", &["autonomous_factories", "nanomaterials"], &[Nation(K::Production, 5), Prestige(4)]),
    // ---- Transport
    t("trunk_routes", "Trunk Roads and Railways", Transport, 0, 1, "path", "Integrated national corridors connect industrial centres, ports, and interior provinces.", &[], &[BuildSpeed(2)]),
    t("container_logistics", "Container Logistics", Transport, 1, 0, "package", "Intermodal containerisation standardises maritime, rail, and road freight across global hubs.", &["trunk_routes", "precision_engineering"], &[Nation(K::Production, 1), Freight(10)]),
    either(t("high_speed_rail", "High-Speed Rail", Transport, 1, 1, "train", "Dedicated high-speed passenger corridors link major metropolitan regions and cut oil demand. Mutually exclusive with Smart Motorways.", &["trunk_routes"], &[Nation(K::Production, 1), Saves(Good::Oil, 5), CleanAir(3)]), "smart_motorways"),
    either(t("smart_motorways", "Smart Motorways", Transport, 1, 2, "steering_wheel", "Active traffic management and expanded highway networks prioritise road freight and automotive mobility. Mutually exclusive with High-Speed Rail.", &["trunk_routes"], &[Nation(K::Production, 1), Output(Good::Vehicles, 5)]), "high_speed_rail"),
    law(t("supply_networks", "Global Supply Networks", Transport, 2, 0, "globe", "Digitised customs and synchronised multi-tier logistics integrate domestic industry into world trade.", &["container_logistics"], &[Nation(K::Production, 2), Freight(8)]), &[S::OpenTrade], K::Production, 1),
    t("low_cost_aviation", "Low-Cost Aviation", Transport, 2, 2, "airplane", "Point-to-point regional air carriers expand tourism, business travel, and commercial connectivity.", &["trunk_routes", "packet_networks"], &[Output(Good::Consumer, 3), Nation(K::InfluenceGain, 3)]),
    t("automated_ports", "Automated Ports", Transport, 3, 0, "anchor", "Robotic gantry cranes and automated container yards double maritime cargo throughput.", &["supply_networks", "industrial_robotics"], &[Freight(12), Output(Good::Consumer, 2)]),
    t("electric_vehicles", "Electric Vehicles", Transport, 3, 1, "car", "Mass-market battery drivetrains and charging networks reshape automotive manufacturing and cut petroleum use.", &["industrial_robotics", "wind_farms"], &[Output(Good::Vehicles, 6), Saves(Good::Oil, 10)]),
    t("self_driving_freight", "Self-Driving Freight", Transport, 4, 1, "truck", "Autonomous commercial convoys lower long-haul shipping costs and operate continuously.", &["electric_vehicles", "machine_learning"], &[Nation(K::Production, 1), Output(Good::Services, 3)]),
    t("vacuum_lines", "Vacuum Lines", Transport, 5, 1, "rocket", "Low-pressure maglev transit tubes deliver continental cargo and passenger speeds rivaling aviation.", &["self_driving_freight", "nanomaterials"], &[Nation(K::Production, 2), Saves(Good::Oil, 8), Prestige(3)]),
    // ---- Computing
    t("microelectronics", "Microelectronics", Computing, 0, 0, "cpu", "Domestic clean-room fabrication establishes a foundational semiconductor and electronics sector.", &[], &[Unlock(Good::Electronics)]),
    t("packet_networks", "Packet Networks", Computing, 0, 2, "wifi_high", "National IP backbones connect universities, ministries, and commercial enterprises.", &[], &[Unlock(Good::Services)]),
    t("deep_submicron_chips", "Deep Submicron Chips", Computing, 1, 0, "circuitry", "Shrinking transistor geometries double compute density and expand high-tech export capacity.", &["microelectronics"], &[Output(Good::Electronics, 5)]),
    law(t("electronic_government", "Electronic Government", Computing, 1, 1, "bank", "Digital tax filing, registries, and public portals reduce administrative friction and improve compliance.", &["packet_networks"], &[Nation(K::Income, 4), Nation(K::PublicMood, 1)]), &[S::ConsumptionTax, S::ProgressiveTax], K::Income, 2),
    t("broadband_networks", "Broadband Networks", Computing, 1, 2, "broadcast", "High-speed fibre and DSL access accelerate digital commerce, media, and collaborative research.", &["packet_networks"], &[Output(Good::Services, 5), Nation(K::Research, 2)]),
    t("many_core_processors", "Many-Core Processors", Computing, 2, 0, "cpu", "Parallel processor architectures sustain performance scaling across servers and workstations.", &["deep_submicron_chips"], &[Output(Good::Electronics, 4), Nation(K::Research, 1)]),
    t("mobile_computing", "Mobile Computing", Computing, 2, 1, "device_mobile", "Smartphones and cellular data networks put real-time computing and digital services into every household.", &["deep_submicron_chips", "broadband_networks"], &[Output(Good::Electronics, 4), Output(Good::Services, 3)]),
    t("cloud_platforms", "Cloud Platforms", Computing, 2, 2, "stack", "Hyperscale data centres deliver elastic computing and enterprise software across the economy.", &["broadband_networks"], &[Output(Good::Services, 6)]),
    t("extreme_lithography", "Extreme Lithography", Computing, 3, 0, "microscope", "Extreme ultraviolet lithography enables leading-edge logic and memory chip fabrication.", &["many_core_processors"], &[Output(Good::Electronics, 8)]),
    law(either(t("open_networks", "Open Networks", Computing, 3, 1, "chats", "Unrestricted digital platforms foster innovation, soft power, and global media reach. Mutually exclusive with Watched Networks.", &["cyber_defence", "mobile_computing"], &[Output(Good::Services, 5), Nation(K::InfluenceGain, 8)]), "watched_networks"), &[S::FreePress, S::OpenRecords], K::InfluenceGain, 5),
    t("machine_learning", "Machine Learning", Computing, 3, 2, "brain", "Large-scale statistical models automate pattern recognition, scientific analysis, and service workflows.", &["cloud_platforms"], &[Nation(K::Research, 5), Output(Good::Services, 2)]),
    law(either(t("watched_networks", "Watched Networks", Computing, 3, 3, "eye", "Sovereign internet controls and deep-packet inspection strengthen internal security and state oversight. Mutually exclusive with Open Networks.", &["cyber_defence", "mobile_computing"], &[Nation(K::Covert, 16), Nation(K::PublicMood, 1)]), "open_networks"), &[S::StatePress, S::LicensedPress, S::SecretPolice], K::Income, 3),
    t("digital_money", "State Digital Money", Computing, 4, 1, "coins", "Central bank digital currency modernises settlement rails and expands fiscal visibility.", &["electronic_government", "cloud_platforms"], &[Nation(K::Income, 2), Nation(K::Covert, 3)]),
    t("general_ai", "General Intelligence", Computing, 4, 2, "lightbulb", "Autonomous reasoning systems accelerate R&D, industrial optimisation, and strategic planning.", &["machine_learning", "extreme_lithography"], &[Nation(K::Research, 8), Nation(K::Production, 3), Prestige(3)]),
    t("quantum_computing", "Quantum Computing", Computing, 5, 1, "atom", "Fault-tolerant quantum processors solve intractable problems in molecular chemistry and materials science.", &["extreme_lithography", "general_ai"], &[Output(Good::Pharma, 6), Output(Good::Chemicals, 6), Nation(K::Research, 5)]),
    // ---- Energy
    t("combined_cycle", "Combined-Cycle Power", Energy, 0, 1, "engine", "Dual-stage gas and steam turbines raise thermal efficiency and reduce natural gas consumption.", &[], &[Saves(Good::Gas, 5)]),
    t("horizontal_drilling", "Horizontal Drilling", Energy, 1, 0, "drop", "Directional wellbores tap previously inaccessible hydrocarbon reservoirs.", &[], &[Deposits(Good::Oil, 20), Deposits(Good::Gas, 20)]),
    t("clean_production", "Clean Production", Energy, 1, 1, "leaf", "Flue-gas scrubbers and modern industrial filtration curb particulate and sulphur emissions.", &["combined_cycle"], &[Method(PlantMethod::Clean)]),
    t("wind_farms", "Wind Farms", Energy, 1, 2, "wind", "Utility-scale onshore and offshore turbines displace coal-fired baseload generation.", &["combined_cycle"], &[Saves(Good::Coal, 8), CleanAir(4)]),
    t("deepwater_fields", "Deepwater Fields", Energy, 2, 0, "drop", "Subsea extraction rigs unlock ultra-deep offshore oil reserves.", &["horizontal_drilling"], &[Deposits(Good::Oil, 30), Output(Good::Oil, 4)]),
    t("smart_grids", "Smart Grids", Energy, 2, 1, "graph", "Automated load balancing and digital metering cut transmission losses and peak fuel demand.", &["combined_cycle", "packet_networks"], &[Saves(Good::Gas, 5), Saves(Good::Coal, 5)]),
    law(t("cheap_solar", "Cheap Solar", Energy, 2, 2, "plant", "Mass-manufactured photovoltaics make solar generation cost-competitive with fossil fuels.", &["wind_farms"], &[Saves(Good::Coal, 9), Saves(Good::Gas, 6), CleanAir(5)]), &[S::GreenTransition, S::CleanAir], K::PublicMood, 1),
    law(t("tight_rock_drilling", "Tight-Rock Drilling", Energy, 3, 0, "hammer", "Hydraulic fracturing unlocks vast shale oil and gas reserves at the cost of local environmental strain.", &["deepwater_fields"], &[Deposits(Good::Oil, 50), Deposits(Good::Gas, 60), CleanAir(-8)]), &[S::ExtractFirst, S::EnergyIndependence], K::Income, 3),
    t("carbon_capture", "Carbon Capture", Energy, 3, 1, "arrow_down", "Industrial carbon sequestration reduces heavy-industry emissions while aiding enhanced oil recovery.", &["clean_production", "smart_grids"], &[CleanAir(12), Output(Good::Oil, 3)]),
    t("grid_batteries", "Grid Batteries", Energy, 3, 2, "lightning", "Utility-scale battery storage stabilises intermittent renewables and cuts fossil peaker use.", &["cheap_solar", "smart_grids"], &[Saves(Good::Gas, 10), Saves(Good::Coal, 9), CleanAir(5)]),
    either(t("advanced_reactors", "Advanced Reactors", Energy, 4, 0, "nuclear_plant", "Small modular and passively safe reactors supply firm, zero-carbon baseload power. Mutually exclusive with Green Hydrogen.", &["carbon_capture", "grid_batteries"], &[Saves(Good::Coal, 20), Saves(Good::Gas, 12), Prestige(2)]), "green_hydrogen"),
    t("deep_geothermal", "Deep Geothermal", Energy, 4, 1, "fire", "Enhanced deep-bore drilling taps continuous subterranean heat for reliable baseload electricity.", &["tight_rock_drilling"], &[Saves(Good::Gas, 8), Saves(Good::Coal, 8)]),
    either(t("green_hydrogen", "Green Hydrogen", Energy, 4, 2, "waves", "Electrolytic hydrogen decarbonises steelmaking, shipping, and heavy industrial heat. Mutually exclusive with Advanced Reactors.", &["grid_batteries"], &[Saves(Good::Oil, 8), Output(Good::Steel, 8), CleanAir(12)]), "advanced_reactors"),
    t("fusion_power", "Fusion Power", Energy, 5, 1, "atom", "Commercial magnetic-confinement fusion provides abundant, clean energy with minimal fuel constraints.", &["grid_batteries", "nanomaterials"], &[Saves(Good::Gas, 22), Saves(Good::Coal, 22), Saves(Good::Oil, 10), CleanAir(12), Prestige(7)]),
    // ---- Farming
    t("high_yield_seeds", "High-Yield Seeds", Food, 0, 1, "grains", "Selective hybrid cultivars increase staple grain output per hectare.", &[], &[Output(Good::Grain, 2)]),
    t("drip_irrigation", "Drip Irrigation", Food, 1, 0, "drop", "Micro-irrigation conserves water and reduces fertiliser runoff in arid agricultural regions.", &["high_yield_seeds"], &[Output(Good::Grain, 3), Saves(Good::Chemicals, 2)]),
    t("cold_chains", "Cold Chains", Food, 1, 2, "truck", "Refrigerated storage and transport cut post-harvest spoilage and expand food trade.", &["high_yield_seeds", "trunk_routes"], &[Saves(Good::Grain, 3), Output(Good::Consumer, 2)]),
    t("precision_farming", "Precision Farming", Food, 2, 0, "tractor", "GPS-guided machinery and soil sensors tailor irrigation and inputs to every field.", &["drip_irrigation", "packet_networks"], &[Output(Good::Grain, 4), Saves(Good::Chemicals, 3)]),
    t("food_traceability", "Farm-to-Fork Records", Food, 2, 2, "scroll", "Digital supply-chain auditing improves food safety and meets strict export standards.", &["cold_chains"], &[Output(Good::Consumer, 2), Nation(K::EnvoyEffect, 3)]),
    either(t("engineered_crops", "Engineered Crops", Food, 3, 0, "dna", "Genetically modified staples resist drought and pests to maximise domestic yields. Mutually exclusive with Ecological Farming.", &["precision_farming", "genome_mapping"], &[Output(Good::Grain, 7), Nation(K::EnvoyEffect, -2)]), "ecological_farming"),
    law(either(t("ecological_farming", "Ecological Farming", Food, 3, 2, "tree", "Regenerative agronomy lowers chemical dependence and protects soil health. Mutually exclusive with Engineered Crops.", &["precision_farming", "food_traceability"], &[Output(Good::Grain, 3), Saves(Good::Chemicals, 8), CleanAir(4)]), "engineered_crops"), &[S::CleanAir, S::GreenTransition], K::PublicMood, 1),
    t("vertical_farms", "Vertical Farms", Food, 4, 1, "buildings", "Controlled-environment hydroponic towers produce year-round urban harvests near consumers.", &["precision_farming", "cheap_solar"], &[Output(Good::Grain, 3), Saves(Good::Oil, 2)]),
    t("cultured_protein", "Cultured Protein", Food, 4, 2, "flask", "Cellular agriculture lowers livestock feed demand and agricultural emissions.", &["food_traceability", "gene_editing"], &[Saves(Good::Grain, 8), CleanAir(3)]),
    t("climate_proof_harvests", "Climate-Proof Harvests", Food, 5, 1, "shield", "Heat-tolerant genetics and automated climate-controlled farming insulate national food security.", &["vertical_farms", "gene_editing"], &[Output(Good::Grain, 5), Nation(K::InfluenceGain, 5)]),
    // ---- Medicine
    t("modern_pharmacology", "Modern Pharmacology", Medicine, 0, 1, "pill", "Clinical trial standards and domestic synthesis establish a modern pharmaceutical industry.", &[], &[Unlock(Good::Pharma)]),
    t("genome_mapping", "Genome Mapping", Medicine, 1, 0, "dna", "High-throughput DNA sequencing accelerates biomedical research and drug discovery.", &["modern_pharmacology"], &[Output(Good::Pharma, 5), Nation(K::Research, 1)]),
    law(t("universal_vaccination", "Universal Vaccination", Medicine, 1, 1, "first_aid", "Nationwide immunisation campaigns curb infectious disease and bolster public health diplomacy.", &["modern_pharmacology"], &[Nation(K::PublicMood, 1), Nation(K::EnvoyEffect, 3)]), &[S::UniversalCare, S::SocialInsurance], K::EnvoyEffect, 3),
    t("medical_imaging", "Medical Imaging", Medicine, 1, 2, "search", "High-resolution MRI and CT diagnostics improve early detection and hospital outcomes.", &["modern_pharmacology", "microelectronics"], &[Output(Good::Pharma, 3), Output(Good::Electronics, 2)]),
    t("targeted_therapies", "Targeted Therapies", Medicine, 2, 0, "crosshair", "Biologics and molecularly targeted drugs raise treatment efficacy for oncology and chronic illness.", &["genome_mapping"], &[Output(Good::Pharma, 6)]),
    t("telemedicine", "Telemedicine", Medicine, 2, 1, "medic", "Remote clinical consultations extend specialist care into rural and underserved provinces.", &["universal_vaccination", "broadband_networks"], &[Nation(K::PublicMood, 1), Output(Good::Services, 2)]),
    t("messenger_vaccines", "Messenger Vaccines", Medicine, 3, 0, "aid", "Programmable mRNA platforms enable rapid vaccine development against emerging pathogens.", &["targeted_therapies"], &[Output(Good::Pharma, 8), Nation(K::EnvoyEffect, 5)]),
    t("gene_editing", "Gene Editing", Medicine, 3, 1, "pen_nib", "CRISPR-class genetic engineering unlocks therapies for inherited diseases and resilient crops.", &["targeted_therapies", "telemedicine"], &[Output(Good::Pharma, 5), Output(Good::Grain, 3)]),
    either(t("personal_medicine", "Personal Medicine", Medicine, 4, 0, "user", "Genomic profiling and AI diagnostics tailor high-margin treatments to individual patients. Mutually exclusive with Prevention First.", &["messenger_vaccines", "machine_learning"], &[Output(Good::Pharma, 10), Output(Good::Services, 3)]), "prevention_first"),
    law(t("care_robotics", "Care Robotics", Medicine, 4, 1, "hand_heart", "Assistive robotics and automated hospital logistics offset demographic ageing.", &["telemedicine", "industrial_robotics"], &[Nation(K::Production, 1), Nation(K::PublicMood, 1)]), &[S::ClosedBorders, S::GuestWorkers], K::Production, 1),
    law(either(t("prevention_first", "Prevention First", Medicine, 4, 2, "heart", "Population-wide screening and preventive care lower long-term healthcare costs and raise workforce health. Mutually exclusive with Personal Medicine.", &["telemedicine", "medical_imaging"], &[Nation(K::PublicMood, 1), Nation(K::Production, 1)]), "personal_medicine"), &[S::UniversalCare, S::SocialInsurance], K::Production, 1),
    t("regenerative_medicine", "Regenerative Medicine", Medicine, 5, 0, "heart", "Bioengineered tissues and stem-cell therapies restore damaged organs and extend healthy lifespans.", &["messenger_vaccines", "gene_editing"], &[Nation(K::PublicMood, 2), Nation(K::InfluenceGain, 7), Prestige(4)]),
    t("neural_interfaces", "Neural Interfaces", Medicine, 5, 2, "brain", "High-bandwidth brain-computer links restore mobility and pioneer new cognitive tools.", &["care_robotics", "general_ai"], &[Nation(K::Research, 4), Output(Good::Pharma, 3)]),
    // ---- Society
    t("mass_schooling", "Mass Schooling", Society, 0, 1, "student", "Universal secondary education builds a literate, adaptable workforce ready to absorb new methods.", &[], &[Learning(4)]),
    law(t("open_universities", "Open Universities", Society, 1, 0, "graduation", "Independent research universities and open academic exchange accelerate scientific output.", &["mass_schooling"], &[Nation(K::Research, 5)]), &[S::OpenUniversities], K::Research, 3),
    unelected(t("academy_cities", "Academy Cities", Society, 1, 2, "castle_turret", "Dedicated state research enclaves concentrate strategic talent under tight operational security.", &["mass_schooling"], &[Nation(K::Research, 3), Secrecy(10)]), K::Research, 4),
    t("lifelong_learning", "Lifelong Learning", Society, 2, 0, "book", "Continuous adult retraining helps workers transition smoothly as industries modernise.", &["open_universities"], &[Nation(K::Production, 1), Nation(K::Research, 2)]),
    t("research_parks", "Research Parks", Society, 2, 1, "buildings", "Co-located university labs, incubators, and corporate R&D centres expand national research capacity.", &["mass_schooling", "broadband_networks"], &[Team]),
    law(t("skills_register", "National Skills Register", Society, 2, 2, "list", "Centralised vocational tracking aligns technical training with industrial labour shortages.", &["academy_cities", "electronic_government"], &[Nation(K::Production, 1), Learning(3)]), &[S::OfficialUnions, S::BoardSeats, S::CommandEconomy], K::Production, 1),
    t("social_statistics", "Live Statistics", Society, 3, 0, "chart", "Real-time economic and demographic telemetry sharpens fiscal and policy responsiveness.", &["lifelong_learning", "electronic_government"], &[Nation(K::Income, 2), Nation(K::PublicMood, 1)]),
    t("machine_translation", "Machine Translation", Society, 3, 2, "chats", "Neural translation breaks down language barriers in diplomacy, trade, and technical literature.", &["cloud_platforms", "skills_register"], &[Nation(K::EnvoyEffect, 5), Learning(5)]),
    t("personal_tutors", "Personal Tutors", Society, 4, 1, "lightbulb", "Adaptive AI instruction raises STEM mastery and accelerates workforce upskilling.", &["lifelong_learning", "machine_learning"], &[Nation(K::Research, 5), Learning(3)]),
    t("long_range_institutions", "Long-Range Institutions", Society, 5, 1, "hourglass", "Independent strategic planning bodies align multi-decade infrastructure, climate, and R&D policy.", &["personal_tutors", "social_statistics"], &[Nation(K::InfluenceGain, 6), Nation(K::Research, 3), Nation(K::PublicMood, 1)]),
    // ---- Space
    t("sounding_rockets", "Sounding Rockets", Space, 0, 1, "rocket", "Suborbital launch programmes build propulsion expertise, telemetry, and aerospace talent.", &[], &[Prestige(1), Output(Good::Arms, 1)]),
    t("satellite_imaging", "Satellite Imaging", Space, 1, 0, "map", "Electro-optical reconnaissance satellites provide persistent strategic intelligence.", &["sounding_rockets", "microelectronics"], &[Nation(K::Covert, 4), Spying(5)]),
    t("communications_satellites", "Communications Satellites", Space, 1, 2, "broadcast", "Geostationary and orbital relays expand global broadcasting, banking, and diplomatic links.", &["sounding_rockets", "packet_networks"], &[Output(Good::Services, 2), Nation(K::InfluenceGain, 2)]),
    t("satellite_navigation", "Satellite Navigation", Space, 2, 1, "compass", "Sovereign positioning constellations improve maritime logistics, aviation, and precision timing.", &["satellite_imaging", "communications_satellites"], &[Nation(K::Production, 1), Freight(4)]),
    law(either(t("reusable_rockets", "Reusable Rockets", Space, 3, 0, "rocket_launch", "Propulsively landed boosters slash orbital launch costs and catalyze a commercial space sector. Mutually exclusive with Heavy-Lift Rockets.", &["satellite_navigation", "industrial_robotics"], &[Output(Good::Services, 4), Nation(K::Research, 2)]), "heavy_lift"), &[S::FreeMarket, S::SocialMarket], K::Research, 2),
    t("earth_observation", "Earth Observation", Space, 3, 1, "globe", "Multispectral orbital mapping locates mineral deposits and monitors global crop and climate trends.", &["satellite_imaging", "cloud_platforms"], &[Deposits(Good::Metals, 20), Nation(K::EnvoyEffect, 3)]),
    law(either(t("heavy_lift", "Heavy-Lift Rockets", Space, 3, 2, "rocket", "Super-heavy state launch vehicles project strategic prestige and deploy massive orbital payloads. Mutually exclusive with Reusable Rockets.", &["satellite_navigation", "advanced_alloys"], &[Nation(K::InfluenceGain, 6), Output(Good::Arms, 4), Prestige(4)]), "reusable_rockets"), &[S::CommandEconomy, S::GuidedMarket], K::InfluenceGain, 4),
    t("satellite_swarms", "Satellite Swarms", Space, 4, 0, "dots_three_outline", "Low-Earth mega-constellations deliver resilient global broadband and tactical battlefield connectivity.", &["satellite_navigation", "mobile_computing"], &[Output(Good::Services, 3), Nation(K::Combat, 1)]),
    t("orbital_workshops", "Orbital Workshops", Space, 4, 2, "wrench", "Microgravity manufacturing yields ultra-pure semiconductors, fibre optics, and pharmaceuticals.", &["satellite_navigation", "industrial_robotics"], &[Output(Good::Electronics, 4), Output(Good::Pharma, 3)]),
    t("asteroid_prospecting", "Asteroid Prospecting", Space, 5, 0, "mountains", "Autonomous deep-space probes survey and extract platinum-group metals from near-Earth bodies.", &["orbital_workshops", "autonomous_factories"], &[Deposits(Good::Metals, 30), Prestige(4)]),
    t("orbital_solar", "Orbital Solar Power", Space, 5, 2, "lightning", "Space-based solar arrays beam uninterrupted baseload power to terrestrial rectenna stations.", &["orbital_workshops", "grid_batteries"], &[Saves(Good::Coal, 8), Saves(Good::Gas, 8), Prestige(3)]),
    // ---- Land forces
    t("combined_arms", "Combined Arms", Land, 0, 1, "jeep", "Coordinated armour, infantry, artillery, and engineer doctrine maximises battlefield effectiveness.", &[], &[Force(Branch::Army, 2)]),
    t("composite_armour", "Composite Armour", Land, 1, 0, "shield", "Layered ceramic and reactive armour improves survivability for mechanised formations.", &["combined_arms"], &[Force(Branch::Army, 2), Nation(K::Procurement, 3)]),
    t("networked_command", "Networked Command", Land, 1, 1, "broadcast", "Digital battle-management systems share real-time targeting and positioning across units.", &["combined_arms", "packet_networks"], &[Nation(K::Combat, 2)]),
    t("night_vision", "Night Vision", Land, 1, 2, "eye", "Thermal sights and image intensifiers enable sustained round-the-clock ground operations.", &["combined_arms", "microelectronics"], &[Force(Branch::Army, 2)]),
    t("precision_artillery", "Precision Artillery", Land, 2, 0, "crosshair", "GPS-guided shells and counter-battery radar deliver decisive fire support with smaller logistics tails.", &["composite_armour", "guided_weapons"], &[Force(Branch::Army, 3)]),
    law(either(t("professional_core", "Professional Core", Land, 3, 0, "medal", "An elite all-volunteer force prioritises combat quality and expeditionary readiness over size. Mutually exclusive with Mass Reserve.", &["networked_command", "precision_artillery"], &[Nation(K::Combat, 4), Nation(K::Procurement, -5)]), "mass_reserve"), &[S::VolunteerArmy], K::Combat, 1),
    t("drone_nets", "Drone Nets", Land, 3, 1, "prohibit", "Short-range electronic warfare and point-defence systems counter loitering munitions and tactical UAVs.", &["unmanned_aircraft", "night_vision"], &[Force(Branch::Army, 3)]),
    law(either(t("mass_reserve", "Mass Reserve", Land, 3, 2, "users_four", "Deep mobilisation reserves and standardised equipment sustain high-intensity territorial defence. Mutually exclusive with Professional Core.", &["networked_command", "night_vision"], &[Nation(K::Procurement, 14), Force(Branch::Army, 3)]), "professional_core"), &[S::NationalService, S::SelectiveService, S::PoliticalArmy], K::Combat, 1),
    t("robotic_ground_units", "Robotic Ground Units", Land, 4, 1, "robot", "Unmanned ground vehicles handle reconnaissance, logistics, and urban assault support.", &["drone_nets", "machine_learning"], &[Force(Branch::Army, 4), Output(Good::Arms, 3)]),
    t("sensor_frontiers", "Sensor Frontiers", Land, 5, 1, "barricade", "Integrated acoustic, radar, and optical border grids detect incursions before forces can mass.", &["robotic_ground_units", "satellite_swarms"], &[Force(Branch::Army, 5), Nation(K::Covert, 3)]),
    // ---- Air and sea
    t("guided_weapons", "Guided Weapons", AirSea, 0, 0, "target", "Laser- and satellite-guided munitions raise strike accuracy and defence-industry export value.", &[], &[Output(Good::Arms, 3)]),
    t("radar_networks", "Radar Networks", AirSea, 0, 2, "gauge", "Integrated air-defence and maritime surveillance grids coordinate interception across theatres.", &[], &[Force(Branch::Air, 1), Force(Branch::Navy, 1)]),
    t("stealth_aircraft", "Stealth Aircraft", AirSea, 1, 0, "airplane", "Low-observable airframes and radar-absorbent materials penetrate contested airspace.", &["guided_weapons", "radar_networks"], &[Force(Branch::Air, 3)]),
    t("strategic_lift", "Strategic Lift", AirSea, 1, 1, "parachute", "Heavy transport aircraft and roll-on sealift project brigades and supplies across long distances.", &["trunk_routes", "radar_networks"], &[Nation(K::Procurement, 3), Force(Branch::Air, 1)]),
    t("missile_ships", "Missile Ships", AirSea, 1, 2, "boat", "Vertical-launch surface combatants combine area air defence with long-range anti-ship fires.", &["guided_weapons", "radar_networks"], &[Force(Branch::Navy, 4)]),
    t("unmanned_aircraft", "Unmanned Aircraft", AirSea, 2, 0, "drone", "Medium- and high-altitude UAVs provide persistent reconnaissance and precision strike.", &["networked_command", "radar_networks"], &[Force(Branch::Air, 4)]),
    t("loyal_wingmen", "Loyal Wingmen", AirSea, 3, 0, "airplane", "Autonomous unmanned combat aircraft operate alongside piloted fighters to expand sortie mass.", &["unmanned_aircraft", "stealth_aircraft"], &[Force(Branch::Air, 5)]),
    either(t("carrier_groups", "Carrier Groups", AirSea, 3, 1, "anchor", "Blue-water aircraft carrier strike groups project airpower and diplomatic weight across every ocean. Mutually exclusive with Silent Submarines.", &["missile_ships", "strategic_lift"], &[Force(Branch::Navy, 5), Nation(K::InfluenceGain, 5), Nation(K::Procurement, -3)]), "silent_submarines"),
    either(t("silent_submarines", "Silent Submarines", AirSea, 3, 2, "waves", "Acoustic quieting and air-independent propulsion grant covert sea denial and deterrent survivability. Mutually exclusive with Carrier Groups.", &["missile_ships", "specialty_chemicals"], &[Force(Branch::Navy, 8), Nation(K::Covert, 4)]), "carrier_groups"),
    t("autonomous_swarms", "Autonomous Swarms", AirSea, 4, 0, "drone", "Coordinated low-cost drone swarms saturate enemy air defences and naval escorts.", &["unmanned_aircraft", "machine_learning"], &[Nation(K::Combat, 2), Output(Good::Arms, 4)]),
    t("hypersonic_weapons", "Hypersonic Weapons", AirSea, 4, 2, "rocket", "Manoeuvring Mach-5+ glide vehicles compress defender reaction windows against high-value targets.", &["missile_ships", "advanced_alloys"], &[Force(Branch::Navy, 4), Force(Branch::Air, 2)]),
    t("directed_energy", "Directed Energy", AirSea, 5, 1, "lightning", "High-energy laser and microwave defences defeat missiles and drones at minimal cost per shot.", &["hypersonic_weapons", "grid_batteries"], &[Force(Branch::Air, 4), Force(Branch::Navy, 5)]),
    // ---- Strategic
    t("signals_intelligence", "Signals Intelligence", Strategic, 0, 1, "ear", "Intercept stations and traffic analysis monitor foreign diplomatic and military communications.", &[], &[Spying(5)]),
    t("strong_encryption", "Strong Encryption", Strategic, 1, 0, "key", "Modern cryptographic standards protect state cables, banking networks, and defence data.", &["signals_intelligence", "packet_networks"], &[Secrecy(10), Nation(K::Covert, 3)]),
    t("early_warning_radar", "Early-Warning Radar", Strategic, 1, 2, "binoculars", "Over-the-horizon phased-array radar detects ballistic launches at continental range.", &["signals_intelligence", "radar_networks"], &[Nation(K::Combat, 1)]),
    t("cyber_defence", "Cyber Defence", Strategic, 2, 0, "lock", "National incident-response teams harden power grids, ministries, and defence contractors.", &["strong_encryption", "electronic_government"], &[Nation(K::Covert, 8), Secrecy(10)]),
    t("open_sources", "Open-Source Intelligence", Strategic, 2, 1, "newspaper", "Automated analysis of commercial imagery, shipping data, and public feeds enriches foreign reporting.", &["signals_intelligence", "broadband_networks"], &[Nation(K::Covert, 3), Nation(K::EnvoyEffect, 2)]),
    t("missile_defence", "Missile Defence", Strategic, 2, 2, "shield_chevron", "Layered midcourse and terminal interceptors shield critical bases and population centres.", &["early_warning_radar", "guided_weapons"], &[Nation(K::Combat, 2)]),
    either(t("offensive_cyber", "Offensive Cyber Units", Strategic, 3, 0, "bomb", "Dedicated cyber-operations commands conduct espionage and disrupt adversary networks. Mutually exclusive with Hardened State.", &["cyber_defence"], &[Nation(K::Covert, 8), Spying(25)]), "hardened_state"),
    either(t("hardened_state", "Hardened State", Strategic, 3, 1, "castle_turret", "Zero-trust government architecture and air-gapped infrastructure blunt foreign intrusion. Mutually exclusive with Offensive Cyber Units.", &["cyber_defence"], &[Secrecy(30), Nation(K::Covert, 6), Output(Good::Services, 3)]), "offensive_cyber"),
    t("virtual_test_range", "Virtual Test Range", Strategic, 3, 2, "television", "High-fidelity supercomputer simulations validate weapons systems without costly live trials.", &["missile_defence", "many_core_processors"], &[Nation(K::Procurement, 3), Output(Good::Arms, 3)]),
    t("truth_forensics", "Truth Forensics", Strategic, 4, 1, "fingerprint", "Cryptographic media provenance and anomaly detection counter synthetic disinformation campaigns.", &["cyber_defence", "machine_learning"], &[Nation(K::Covert, 5), Nation(K::PublicMood, 1)]),
    t("quantum_keys", "Quantum Keys", Strategic, 5, 0, "key", "Quantum key distribution and post-quantum ciphers secure state traffic against future decryption.", &["cyber_defence", "extreme_lithography"], &[Secrecy(20), Nation(K::Covert, 6)]),
    t("orbital_warning", "Orbital Early Warning", Strategic, 5, 2, "binoculars", "Infrared tracking constellations detect missile and hypersonic launches globally in real time.", &["missile_defence", "satellite_swarms"], &[Nation(K::Combat, 3), Nation(K::InfluenceGain, 6), Prestige(4)]),
];
