#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../shared/own_process.rs"]
mod own_process;
#[allow(dead_code)]
#[path = "../shared/pretend.rs"]
mod pretend;
#[path = "../shared/script.rs"]
mod script;
#[path = "../shared/source.rs"]
mod source;

mod alone;
mod asked;
mod burst;
mod bus;
mod child_output;
mod choices;
mod cockpit_models;
mod common;
mod crossing;
mod deeds;
mod demo;
mod demo_replies;
mod doing;
mod drawings;
mod facts;
mod forge_repo;
mod forge_stands;
mod held_time;
mod journal;
mod journal_calls;
mod lack;
mod letters;
mod open_files;
mod phone_scenes;
mod prefs;
mod program;
mod proof;
mod proof_told;
mod scenes;
mod serialization;
mod spoken;
mod spoken_weight;
mod store;
mod store_cockpit;
mod store_forge;
mod store_history;
mod store_made;
mod store_packing;
mod store_pages;
mod store_ports;
mod store_private;
mod store_projects;
mod store_requests;
mod store_roots;
mod store_spending;
mod store_sql;
mod store_trouble;
mod store_unsent;
mod store_weight;
mod team;
mod team_bars;
mod team_faults;
mod team_kept;
mod team_scenes;
mod timeline;
mod timeline_agents;
mod timeline_answers;
mod timeline_cut;
mod timeline_kept;
mod timeline_labels;
mod timeline_outputs;
mod timeline_recovered;
mod trouble;
mod veil_over_bus;
mod whole;
mod wishes;
