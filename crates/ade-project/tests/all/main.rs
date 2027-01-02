#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../../ade-core/tests/shared/own_process.rs"]
mod own_process;
#[allow(dead_code)]
#[path = "../../../ade-core/tests/shared/pretend.rs"]
mod pretend;
#[path = "../../../ade-core/tests/shared/script.rs"]
mod script;

mod config;
mod decisions;
mod detect;
mod files_state;
mod gates;
mod gates_env;
mod gates_quit;
mod ground;
mod kit;
mod kit_removal;
mod knowledge;
mod log_sources;
mod on_device;
mod own_config;
mod services;
mod suggest;
