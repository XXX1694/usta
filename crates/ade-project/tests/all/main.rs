#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../../ade-core/tests/shared/own_process.rs"]
mod own_process;

mod config;
mod decisions;
mod detect;
mod files_state;
mod gates;
mod gates_env;
mod gates_quit;
mod ground;
mod kit;
mod knowledge;
mod log_sources;
mod own_config;
mod services;
mod suggest;
