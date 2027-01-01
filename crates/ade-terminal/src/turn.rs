use std::sync::{Arc, Weak};

use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;

pub(crate) struct InTurn<L>(Arc<FairMutex<Term<L>>>);

pub(crate) struct Later<L>(Weak<FairMutex<Term<L>>>);

impl<L> InTurn<L> {
    pub(crate) fn new(term: Term<L>) -> Self {
        Self(Arc::new(FairMutex::new(term)))
    }

    pub(crate) fn with<T>(&self, does: impl FnOnce(&mut Term<L>) -> T) -> T {
        let _turn = self.0.lease();
        does(&mut self.0.lock_unfair())
    }

    pub(crate) fn for_its_reader(&self) -> Arc<FairMutex<Term<L>>> {
        Arc::clone(&self.0)
    }

    pub(crate) fn later(&self) -> Later<L> {
        Later(Arc::downgrade(&self.0))
    }
}

impl<L> Clone for InTurn<L> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<L> Later<L> {
    pub(crate) fn still_there(&self) -> Option<InTurn<L>> {
        self.0.upgrade().map(InTurn)
    }
}
