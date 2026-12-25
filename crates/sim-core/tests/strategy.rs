//! Tests of the grand strategy layer, built as one program: every separate program
//! would compile the simulation's generic code again. Add new files to this list;
//! `scripts/validate.py` fails when one is missing.
mod alliances;
mod basic_law;
mod bubbles;
mod casus;
mod cheats;
mod cities;
mod currencies;
mod economy;
mod economy_budget;
mod economy_orders;
mod economy_report;
mod embassies;
mod espionage;
mod focus_trees;
mod grand_strategy;
mod handover;
mod home_market;
mod independence;
mod industry;
mod korea_canada;
mod laws;
mod nuclear;
mod organisations;
mod parties;
mod playable_countries;
mod politics;
mod pops;
mod population;
mod province_war;
mod provinces;
mod rebellion;
mod research;
mod routes;
mod slow_effects;
mod society;
mod start_of_2000;
mod statecraft;
mod stories;
mod theatre;
mod trade;
mod unions;
mod world_countries;
mod world_people;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;
