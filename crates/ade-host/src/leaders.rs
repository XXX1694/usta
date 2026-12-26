use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::processes::{inhabited, started_at};

type Known = BTreeMap<u32, Option<i64>>;

#[derive(Clone, Default)]
pub(crate) struct Leaders(Arc<Mutex<Known>>);

impl Leaders {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn has(&self, leader: u32) {
        self.forgets_the_gone();
        self.known().insert(leader, started_at(leader));
    }

    pub(crate) fn has_many(&self) -> bool {
        self.known().len() > 1
    }

    pub(crate) fn forgets_the_gone(&self) {
        let mut known = self.known();
        let still = inhabited(&known.keys().copied().collect());
        known.retain(|leader, began| {
            let now = started_at(*leader);
            let is_another = began.is_some() && now.is_some() && now != *began;
            still.contains(leader) && !is_another
        });
    }

    pub(crate) fn left(&self) -> BTreeSet<u32> {
        self.forgets_the_gone();
        self.known().keys().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt as _;
    use std::process::{Child, Command};

    use super::*;

    fn leads_a_session() -> Child {
        let mut command = Command::new("/bin/sleep");
        command.arg("60");
        unsafe {
            command.pre_exec(|| match libc::setsid() {
                -1 => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
        command.spawn().unwrap()
    }

    #[test]
    fn who_left_is_forgotten_and_who_took_the_number_is_not_ours() {
        let (mut ours, mut gone, mut other) =
            (leads_a_session(), leads_a_session(), leads_a_session());
        let leaders = Leaders::default();
        for child in [&ours, &gone] {
            leaders.has(child.id());
        }
        assert_eq!(leaders.left(), BTreeSet::from([ours.id(), gone.id()]));
        gone.kill().unwrap();
        gone.wait().unwrap();
        assert_eq!(leaders.left(), BTreeSet::from([ours.id()]));
        if let Some(began) = started_at(other.id()) {
            leaders.known().insert(other.id(), Some(began - 3_600));
            assert_eq!(leaders.left(), BTreeSet::from([ours.id()]));
        }
        for child in [&mut ours, &mut other] {
            child.kill().unwrap();
            child.wait().unwrap();
        }
    }
}
