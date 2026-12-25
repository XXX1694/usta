#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../../../ade-core/tests/shared/pretend.rs"]
mod pretend;
#[path = "../../../ade-core/tests/shared/script.rs"]
mod script;

mod cut;
mod hub_find;
mod hub_issues;
mod hub_read;
mod hub_talk;
mod hub_write;
mod keeper;
mod lab;
mod live;
mod rota;
mod said;
