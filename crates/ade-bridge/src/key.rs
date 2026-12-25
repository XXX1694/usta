use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::forwarder::new_token;

#[derive(Clone)]
pub(crate) struct Key(Arc<Mutex<Arc<str>>>);

impl Key {
    pub(crate) fn new() -> io::Result<Self> {
        Ok(Self(Arc::new(Mutex::new(Arc::from(new_token()?)))))
    }

    fn held(&self) -> MutexGuard<'_, Arc<str>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn now(&self) -> Arc<str> {
        Arc::clone(&self.held())
    }

    pub(crate) fn changes(&self) -> io::Result<()> {
        *self.held() = Arc::from(new_token()?);
        Ok(())
    }
}
