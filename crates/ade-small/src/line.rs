use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;

const MOST_WAITING: usize = 3;

#[derive(Default)]
struct Places {
    is_busy: bool,
    waiting: VecDeque<oneshot::Sender<Turn>>,
}

#[derive(Clone, Default)]
pub struct Line(Arc<Mutex<Places>>);

pub struct Turn(Line);

impl Line {
    fn places(&self) -> MutexGuard<'_, Places> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub async fn turn(&self) -> Option<Turn> {
        let comes = {
            let mut places = self.places();
            if !places.is_busy {
                places.is_busy = true;
                return Some(Turn(self.clone()));
            }
            if places.waiting.len() == MOST_WAITING {
                places.waiting.pop_front();
            }
            let (calls, comes) = oneshot::channel();
            places.waiting.push_back(calls);
            comes
        };
        comes.await.ok()
    }

    fn calls_the_next(&self) {
        let next = {
            let mut places = self.places();
            let next = places.waiting.pop_front();
            places.is_busy = next.is_some();
            next
        };
        if let Some(next) = next {
            drop(next.send(Turn(self.clone())));
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.calls_the_next();
    }
}
