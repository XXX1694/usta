use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ade_release::is_being_replaced;

use crate::instance::{self, Instance};

const LONGEST: Duration = Duration::from_secs(15);
const LOOKS_EVERY: Duration = Duration::from_millis(50);

pub(crate) fn claimed_in_turn(home: &Path) -> Option<Instance> {
    if let Some(claimed) = instance::claim(home) {
        return Some(claimed);
    }
    let program = std::env::current_exe().ok()?;
    let claimed = once_it_is_replaced(home, || is_being_replaced(&program))?;
    drop(claimed);
    let refused = Command::new(&program)
        .args(std::env::args_os().skip(1))
        .exec();
    tracing::warn!(error = %refused, "the new version could not take over");
    instance::claim(home)
}

fn once_it_is_replaced(home: &Path, is_replaced: impl Fn() -> bool) -> Option<Instance> {
    if !is_replaced() {
        return None;
    }
    let until = Instant::now() + LONGEST;
    while Instant::now() < until {
        let was_the_last_look = !is_replaced();
        thread::sleep(LOOKS_EVERY);
        let claimed = instance::claim(home);
        if claimed.is_some() || was_the_last_look {
            return claimed;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn who_is_opened_in_the_middle_of_an_exchange_waits_for_its_turn() {
        let home = tempfile::tempdir().unwrap();
        let held = Cell::new(instance::claim(home.path()));
        let looks = Cell::new(0);
        let claimed = once_it_is_replaced(home.path(), || {
            looks.set(looks.get() + 1);
            if looks.get() == 4 {
                held.set(None);
            }
            looks.get() < 4
        });
        assert!(claimed.is_some());
        drop(claimed);

        let other = instance::claim(home.path());
        assert!(other.is_some());
        assert!(
            once_it_is_replaced(home.path(), || false).is_none(),
            "another window is told at once"
        );
    }
}
