use std::cell::Cell;
use std::sync::atomic::{AtomicI64, Ordering};

use chrono::{DateTime, TimeDelta, Utc};

const RUNNING: i64 = i64::MIN;

static HELD_FOR_ALL: AtomicI64 = AtomicI64::new(RUNNING);
static AHEAD_FOR_ALL: AtomicI64 = AtomicI64::new(0);

thread_local! {
    static HELD: Cell<i64> = const { Cell::new(RUNNING) };
}

pub fn now() -> DateTime<Utc> {
    held().unwrap_or_else(|| {
        let now = Utc::now();
        let ahead = AHEAD_FOR_ALL.load(Ordering::SeqCst);
        DateTime::from_timestamp_millis(now.timestamp_millis() + ahead).unwrap_or(now)
    })
}

pub fn hold(at: DateTime<Utc>) {
    HELD.set(at.timestamp_millis());
}

pub fn hold_for_all(at: DateTime<Utc>) {
    HELD_FOR_ALL.store(at.timestamp_millis(), Ordering::SeqCst);
}

pub fn goes_ahead_for_all(by: TimeDelta) {
    AHEAD_FOR_ALL.fetch_add(by.num_milliseconds(), Ordering::SeqCst);
}

pub fn held() -> Option<DateTime<Utc>> {
    [HELD.get(), HELD_FOR_ALL.load(Ordering::SeqCst)]
        .into_iter()
        .find(|held| *held != RUNNING)
        .and_then(DateTime::from_timestamp_millis)
}
