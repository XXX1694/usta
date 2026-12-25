use std::fmt;
use std::sync::{Mutex, PoisonError};

use rusqlite::{Connection, ErrorCode, InterruptHandle};

#[derive(Default)]
pub(super) struct Hurry {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    is_leaving: bool,
    long_work: Option<InterruptHandle>,
}

impl fmt::Debug for Hurry {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Hurry").finish_non_exhaustive()
    }
}

impl Hurry {
    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        change(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(super) fn leave(&self) {
        self.change(|state| {
            state.is_leaving = true;
            if let Some(work) = &state.long_work {
                work.interrupt();
            }
        });
    }

    pub(super) fn is_leaving(&self) -> bool {
        self.change(|state| state.is_leaving)
    }

    pub(super) fn unless_leaving(
        &self,
        connection: &Connection,
        work: impl FnOnce() -> rusqlite::Result<()>,
    ) -> rusqlite::Result<bool> {
        let begins = self.change(|state| {
            state.long_work = (!state.is_leaving).then(|| connection.get_interrupt_handle());
            state.long_work.is_some()
        });
        if !begins {
            return Ok(false);
        }
        let done = work();
        self.change(|state| state.long_work = None);
        match done {
            Err(error) if was_interrupted(&error) => Ok(false),
            done => done.map(|()| true),
        }
    }
}

fn was_interrupted(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::OperationInterrupted)
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use super::*;

    const ENDLESS: &str = "WITH RECURSIVE every(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM every) \
        SELECT COUNT(*) FROM every";

    #[test]
    fn long_work_ends_when_usta_leaves_and_none_begins_after_it() {
        let hurry = Hurry::default();
        let connection = Connection::open_in_memory().unwrap();
        thread::scope(|scope| {
            let hurry = &hurry;
            scope.spawn(move || {
                while !hurry.change(|state| state.long_work.is_some()) {
                    thread::yield_now();
                }
                while !hurry.change(|state| state.long_work.is_none()) {
                    hurry.leave();
                    thread::sleep(Duration::from_millis(1));
                }
            });
            let endless = || connection.execute_batch(ENDLESS);
            assert!(!hurry.unless_leaving(&connection, endless).unwrap());
        });
        let never = || panic!("it does not begin");
        assert!(!hurry.unless_leaving(&connection, never).unwrap());
        let one: i64 = connection
            .query_row("SELECT 1", [], |row| row.get(0))
            .unwrap();
        assert_eq!(one, 1, "what comes after is not interrupted");
    }

    #[test]
    fn a_fault_of_the_work_is_told() {
        let hurry = Hurry::default();
        let connection = Connection::open_in_memory().unwrap();
        let wrong = || connection.execute_batch("VACUUM nobody");
        assert!(hurry.unless_leaving(&connection, wrong).is_err());
        assert!(hurry.unless_leaving(&connection, || Ok(())).unwrap());
    }
}
