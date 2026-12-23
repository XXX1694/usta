use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Waker};
use std::time::{Duration, Instant};

use tokio::sync::watch;

use super::bell::Bell;
use super::picture::Picture;
use super::{Source, State, Status, Wish};

const FIRST_STEP: &str = "Waiting for the first picture";

#[derive(Clone)]
pub struct Feed {
    pictures: watch::Sender<Option<Arc<Picture>>>,
    status: watch::Sender<Status>,
    wishes: watch::Sender<Wish>,
    shown: Arc<AtomicU64>,
}

impl Feed {
    pub(super) fn new(source: Source) -> Self {
        let status = Status {
            state: State::Starting(FIRST_STEP.to_owned()),
            source,
            slow_until: None,
        };
        Self {
            pictures: watch::channel(None).0,
            status: watch::channel(status).0,
            wishes: watch::channel(Wish::default()).0,
            shown: Arc::default(),
        }
    }

    pub fn show(&self, mut picture: Picture) {
        if self.is_over() {
            return;
        }
        picture.number = self.shown.fetch_add(1, Ordering::Relaxed) + 1;
        self.pictures.send_replace(Some(Arc::new(picture)));
        self.say(State::Live);
    }

    pub fn say(&self, state: State) {
        self.status.send_if_modified(|status| {
            let news = status.state != state && !matches!(status.state, State::Closed(_));
            if news {
                status.state = state;
            }
            news
        });
    }

    pub fn work_through(&self, source: Source) {
        self.status.send_if_modified(|status| {
            let news = status.source != source;
            if news {
                status.source = source;
            }
            news
        });
    }

    pub fn is_slow_for(&self, time: Duration) {
        self.status
            .send_modify(|status| status.slow_until = Some(Instant::now() + time));
    }

    pub fn source(&self) -> Source {
        self.status.borrow().source.clone()
    }

    pub fn state(&self) -> State {
        self.status.borrow().state.clone()
    }

    pub fn is_over(&self) -> bool {
        matches!(self.status.borrow().state, State::Closed(_))
    }

    pub fn wish(&self) -> Wish {
        *self.wishes.borrow()
    }

    pub fn wishes(&self) -> watch::Receiver<Wish> {
        self.wishes.subscribe()
    }

    pub fn rest(&self, known: Wish, most: Duration) -> Wish {
        self.rest_beside(&Arc::default(), known, most)
    }

    pub fn rest_beside(&self, bell: &Arc<Bell>, known: Wish, most: Duration) -> Wish {
        let mut wishes = self.wishes.subscribe();
        let news = *wishes.borrow_and_update();
        if news != known {
            return news;
        }
        {
            let waker = Waker::from(Arc::clone(bell));
            let mut listening = Context::from_waker(&waker);
            let mut changed = pin!(wishes.changed());
            if changed.as_mut().poll(&mut listening).is_pending() {
                bell.wait_at_most(most);
            }
        }
        self.wish()
    }

    pub(super) fn pictures(&self) -> watch::Receiver<Option<Arc<Picture>>> {
        self.pictures.subscribe()
    }

    pub(super) fn status(&self) -> watch::Receiver<Status> {
        self.status.subscribe()
    }

    pub(super) fn wish_for(&self, change: impl FnOnce(&mut Wish)) {
        self.wishes.send_if_modified(|wish| {
            let before = *wish;
            change(wish);
            *wish != before
        });
    }
}
