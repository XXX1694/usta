use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct Clock {
    by_hand: Option<Arc<Mutex<Instant>>>,
}

impl Clock {
    pub fn by_hand() -> Self {
        Self {
            by_hand: Some(Arc::new(Mutex::new(Instant::now()))),
        }
    }

    pub fn is_by_hand(&self) -> bool {
        self.by_hand.is_some()
    }

    pub fn now(&self) -> Instant {
        self.by_hand.as_ref().map_or_else(Instant::now, |moment| {
            *moment.lock().unwrap_or_else(PoisonError::into_inner)
        })
    }

    pub fn advance(&self, by: Duration) {
        if let Some(moment) = &self.by_hand {
            *moment.lock().unwrap_or_else(PoisonError::into_inner) += by;
        }
    }
}
