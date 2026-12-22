use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::process::{Child, Command};

static RUNNING: Mutex<Running> = Mutex::new(Running {
    groups: Vec::new(),
    stopped: false,
});

struct Running {
    groups: Vec<u32>,
    stopped: bool,
}

fn running() -> MutexGuard<'static, Running> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn stop_all() {
    let mut running = running();
    running.stopped = true;
    for leader in running.groups.drain(..) {
        kill(leader);
    }
}

pub(super) fn stopped() -> bool {
    running().stopped
}

pub(super) struct Group(Option<u32>);

impl Group {
    pub(super) fn spawn(command: &mut Command) -> Option<io::Result<(Child, Group)>> {
        let mut running = running();
        if running.stopped {
            return None;
        }
        Some(command.spawn().map(|child| {
            let leader = child.id();
            running.groups.extend(leader);
            (child, Group(leader))
        }))
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        let Some(leader) = self.0 else { return };
        let mut running = running();
        if let Some(at) = running.groups.iter().position(|known| *known == leader) {
            running.groups.swap_remove(at);
            kill(leader);
        }
    }
}

#[cfg(unix)]
fn kill(leader: u32) {
    if let Some(leader) = i32::try_from(leader).ok().filter(|leader| *leader > 1) {
        unsafe {
            libc::killpg(leader, libc::SIGKILL);
        }
    }
}

#[cfg(not(unix))]
fn kill(_: u32) {}
