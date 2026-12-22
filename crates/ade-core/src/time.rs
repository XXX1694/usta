use std::sync::atomic::{AtomicI64, Ordering};

use chrono::{DateTime, Utc};

const RUNNING: i64 = i64::MIN;

static HELD: AtomicI64 = AtomicI64::new(RUNNING);

pub fn now() -> DateTime<Utc> {
    held().unwrap_or_else(|| {
        let now = Utc::now();
        DateTime::from_timestamp_millis(now.timestamp_millis()).unwrap_or(now)
    })
}

pub fn hold(at: DateTime<Utc>) {
    HELD.store(at.timestamp_millis(), Ordering::SeqCst);
}

pub fn held() -> Option<DateTime<Utc>> {
    match HELD.load(Ordering::SeqCst) {
        RUNNING => None,
        millis => DateTime::from_timestamp_millis(millis),
    }
}
