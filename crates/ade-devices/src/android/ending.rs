use std::thread;
use std::time::{Duration, Instant};

use crate::loans::kill_group;

const POLL: Duration = Duration::from_millis(50);
const GRACE: Duration = Duration::from_secs(5);

pub(super) fn ask_to_end(leader: u32) {
    if let Some(leader) = process(leader) {
        unsafe {
            libc::killpg(leader, libc::SIGTERM);
        }
    }
}

pub(super) fn end(leader: u32) {
    ask_to_end(leader);
    if !is_gone_within(leader, GRACE) {
        kill_group(leader);
    }
}

pub(super) fn is_gone_within(leader: u32, patience: Duration) -> bool {
    let deadline = Instant::now() + patience;
    while is_running(leader) {
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(POLL);
    }
    true
}

fn is_running(leader: u32) -> bool {
    process(leader).is_some_and(|leader| unsafe { libc::kill(leader, 0) == 0 })
}

fn process(leader: u32) -> Option<i32> {
    i32::try_from(leader).ok().filter(|leader| *leader > 1)
}
