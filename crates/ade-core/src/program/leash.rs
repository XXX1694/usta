use std::io;
use std::process::Child;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

#[derive(Debug, Default)]
struct Held {
    leader: Option<u32>,
    is_cut: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Leash {
    held: Arc<Mutex<Held>>,
}

#[derive(Debug)]
pub(super) struct Loose(Weak<Mutex<Held>>);

impl Loose {
    pub(super) fn cut(&self) {
        if let Some(held) = self.0.upgrade() {
            Leash { held }.cut();
        }
    }

    pub(super) fn is_held(&self) -> bool {
        self.0.strong_count() > 0
    }
}

impl Leash {
    pub(super) fn loose(&self) -> Loose {
        Loose(Arc::downgrade(&self.held))
    }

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
