#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "../../../ade-core/tests/shared/own_process.rs"]
mod own_process;
#[path = "../../../ade-core/tests/shared/script.rs"]
mod script;

mod alone;
mod far;
mod input;
mod pty;
mod screen;
mod weight;
