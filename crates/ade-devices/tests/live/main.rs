#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../all/support/mod.rs"]
mod support;

mod android;
mod android_slow;
mod android_stream;
mod ios;
mod watching;

use std::sync::{Mutex, MutexGuard, PoisonError};

static ONE_DEVICE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    let waits = ONE_DEVICE_AT_A_TIME.lock();
    waits.unwrap_or_else(PoisonError::into_inner)
}
