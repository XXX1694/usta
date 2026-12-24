use std::cell::Cell;
use std::sync::atomic::{AtomicI64, Ordering};

use chrono::{DateTime, Utc};

const RUNNING: i64 = i64::MIN;

static HELD_FOR_ALL: AtomicI64 = AtomicI64::new(RUNNING);

thread_local! {
    static HELD: Cell<i64> = const { Cell::new(RUNNING) };
}

pub fn now() -> DateTime<Utc> {
    held().unwrap_or_else(|| {
        let now = Utc::now();
        DateTime::from_timestamp_millis(now.timestamp_millis()).unwrap_or(now)
    })
}

pub fn hold(at: DateTime<Utc>) {
    HELD.set(at.timestamp_millis());
}

pub fn hold_for_all(at: DateTime<Utc>) {
    HELD_FOR_ALL.store(at.timestamp_millis(), Ordering::SeqCst);
}

pub fn held() -> Option<DateTime<Utc>> {
    [HELD.get(), HELD_FOR_ALL.load(Ordering::SeqCst)]
        .into_iter()
        .find(|held| *held != RUNNING)
        .and_then(DateTime::from_timestamp_millis)
}
