use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

type GiveBack = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct Book {
    next: u64,
    owed: HashMap<u64, GiveBack>,
}

#[derive(Clone, Default)]
pub struct Loans {
    book: Arc<Mutex<Book>>,
}

#[derive(Debug)]
pub struct Loan {
    loans: Loans,
    entry: Option<u64>,
}

impl Loan {
    pub fn stays_owed(mut self) {
        self.entry = None;
    }
}

impl Loans {
    pub fn lend(&self, give_back: impl FnOnce() + Send + 'static) -> Loan {
        let mut book = self.book();
        let entry = book.next;
        book.next += 1;
        book.owed.insert(entry, Box::new(give_back));
        Loan {
            loans: self.clone(),
            entry: Some(entry),
        }
    }

    pub fn call_in(&self) {
        let mut owed: Vec<(u64, GiveBack)> = self.book().owed.drain().collect();
        owed.sort_by_key(|(entry, _)| *entry);
        for (_, give_back) in owed {
            give_back();
        }
    }

    pub fn outstanding(&self) -> usize {
        self.book().owed.len()
    }

    fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for Loans {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Loans")
            .field("outstanding", &self.outstanding())
            .finish()
    }
}

impl Drop for Loan {
    fn drop(&mut self) {
        if let Some(entry) = self.entry {
            self.loans.book().owed.remove(&entry);
        }
    }
}

pub(crate) fn kill_group(leader: u32) {
    if let Some(leader) = killable(leader) {
        unsafe {
            libc::killpg(leader, libc::SIGKILL);
        }
    }
}

pub(crate) fn kill_process(process: u32) {
    if let Some(process) = killable(process) {
        unsafe {
            libc::kill(process, libc::SIGKILL);
        }
    }
}

fn killable(process: u32) -> Option<i32> {
    i32::try_from(process).ok().filter(|process| *process > 1)
}
