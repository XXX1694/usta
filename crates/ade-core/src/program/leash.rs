use std::io;
use std::process::Child;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct Held {
    leader: Option<u32>,
    is_cut: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Leash {
    held: Arc<Mutex<Held>>,
}

impl Leash {
    pub fn cut(&self) {
        let mut held = self.held();
        held.is_cut = true;
        if let Some(leader) = held.leader.take() {
            kill_group(leader);
        }
    }

    pub fn is_cut(&self) -> bool {
        self.held().is_cut
    }

    pub(super) fn hold(&self, leader: u32) {
        let mut held = self.held();
        if held.is_cut {
            kill_group(leader);
        } else {
            held.leader = Some(leader);
        }
    }

    pub(super) fn let_go(&self) {
        self.held().leader = None;
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(super) fn end(child: &mut Child) -> io::Result<()> {
    kill_group(child.id());
    child.kill()?;
    child.wait().map(drop)
}

pub(super) fn kill_group(leader: u32) {
    let leader = i32::try_from(leader).ok().filter(|leader| *leader > 1);
    if let Some(leader) = leader {
        unsafe {
            libc::killpg(leader, libc::SIGKILL);
        }
    }
}
