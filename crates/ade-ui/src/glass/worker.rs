use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

use ade_devices::live::{Bell, Memory, Picture, Pixels};
use anyhow::Result;
use tokio::sync::watch;

use super::body::Family;
use super::painter::Painter;
use super::plain::decoded;
use super::{Painted, Shown};

const PAINTER: &str = "usta-glass";
const READER: &str = "usta-glass-reader";
const ROW: usize = 16;
const NO_BUFFER: Duration = Duration::from_millis(4);

pub(super) type Pictures = watch::Receiver<Option<Arc<Picture>>>;
type Waiting = Pin<Box<dyn Future<Output = Option<Pictures>> + Send>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Aim {
    pub room: (u32, u32),
    pub family: Family,
}

struct Seat {
    pictures: Pictures,
    waiting: Option<Waiting>,
    aim: Aim,
    latest: Option<Arc<Picture>>,
    drawn: Option<(u64, Aim)>,
    shown: watch::Sender<Option<Arc<Shown>>>,
}

struct Opening {
    id: u64,
    pictures: Pictures,
    aim: Aim,
    shown: watch::Sender<Option<Arc<Shown>>>,
}

#[derive(Default)]
struct Orders {
    opened: Vec<Opening>,
    aimed: HashMap<u64, Aim>,
    closed: Vec<u64>,
    read: Vec<(u64, Arc<Picture>)>,
}

#[derive(Default)]
struct Shelf {
    unread: Mutex<HashMap<u64, Arc<Picture>>>,
    bell: Bell,
}

pub(super) struct Desk {
    orders: Mutex<Orders>,
    bell: Arc<Bell>,
    shelf: Shelf,
}

fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Desk {
    pub(super) fn start(painter: impl FnOnce() -> Painter + Send + 'static) -> Arc<Self> {
        let desk = Arc::new(Self {
            orders: Mutex::default(),
            bell: Arc::default(),
            shelf: Shelf::default(),
        });
        let (drawing, reading) = (Arc::clone(&desk), Arc::clone(&desk));
        let started = thread::Builder::new()
            .name(PAINTER.to_owned())
            .spawn(move || drawing.draw(painter()))
            .and_then(|_| {
                thread::Builder::new()
                    .name(READER.to_owned())
                    .spawn(move || reading.read())
            });
        if let Err(error) = started {
            tracing::error!(%error, "the live screens have no thread");
        }
        desk
    }

    pub(super) fn open(
        &self,
        id: u64,
        pictures: Pictures,
        family: Family,
    ) -> watch::Receiver<Option<Arc<Shown>>> {
        let (shown, seen) = watch::channel(None);
        let aim = Aim {
            room: (0, 0),
            family,
        };
        let opening = Opening {
            id,
            pictures,
            aim,
            shown,
        };
        self.order(|orders| orders.opened.push(opening));
        seen
    }

    pub(super) fn aim(&self, id: u64, aim: Aim) {
        self.order(|orders| {
            orders.aimed.insert(id, aim);
        });
    }

    pub(super) fn close(&self, id: u64) {
        self.order(|orders| orders.closed.push(id));
    }

    fn order(&self, give: impl FnOnce(&mut Orders)) {
        give(&mut locked(&self.orders));
        self.bell.ring();
    }

    fn draw(&self, mut painter: Painter) {
        let waker = Waker::from(Arc::clone(&self.bell));
        let mut seats: HashMap<u64, Seat> = HashMap::new();
        let mut starved = false;
        loop {
            if starved {
                self.bell.wait_at_most(NO_BUFFER);
            } else {
                self.bell.wait();
            }
            let orders = std::mem::take(&mut *locked(&self.orders));
            self.seat(orders, &mut seats, &mut painter);
            for (id, seat) in &mut seats {
                if let Some(picture) = seat.newest(&waker) {
                    self.take_in(*id, seat, picture);
                }
            }
            starved = self.paint(&mut seats, &mut painter);
        }
    }

    fn seat(&self, orders: Orders, seats: &mut HashMap<u64, Seat>, painter: &mut Painter) {
        for mut opening in orders.opened {
            opening.pictures.mark_changed();
            let seat = Seat {
                pictures: opening.pictures,
                waiting: None,
                aim: opening.aim,
                latest: None,
                drawn: None,
                shown: opening.shown,
            };
            seats.insert(opening.id, seat);
        }
        for (id, aim) in orders.aimed {
            if let Some(seat) = seats.get_mut(&id) {
                seat.aim = aim;
            }
        }
        for (id, picture) in orders.read {
            if let Some(seat) = seats.get_mut(&id) {
                seat.latest = Some(picture);
            }
        }
        for id in orders.closed {
            seats.remove(&id);
            painter.forget(id);
        }
    }

    fn take_in(&self, id: u64, seat: &mut Seat, picture: Arc<Picture>) {
        if matches!(picture.pixels, Pixels::Encoded(_)) {
            locked(&self.shelf.unread).insert(id, picture);
            self.shelf.bell.ring();
        } else {
            seat.latest = Some(picture);
        }
    }

    fn paint(&self, seats: &mut HashMap<u64, Seat>, painter: &mut Painter) -> bool {
        let mut wanted = Vec::new();
        for (id, seat) in seats.iter() {
            let Some(picture) = &seat.latest else {
                continue;
            };
            let shown = picture.shown_size();
            let body = seat.aim.family.body(shown);
            let fit = body.fit(seat.aim.room, shown, picture.held);
            if seat.drawn == Some((picture.number, seat.aim)) {
                continue;
            }
            if let Some(fit) = fit {
                let size = (fit.picture.width, fit.picture.height);
                wanted.push((*id, Arc::clone(picture), size));
            }
        }
        if wanted.is_empty() {
            return false;
        }
        let painted = painter.paint(&wanted);
        let complete = painted.len() == wanted.len();
        for (id, picture, painted) in painted {
            if let Some(seat) = seats.get_mut(&id) {
                seat.drawn = Some((picture.number, seat.aim));
                seat.hand_out(&picture, painted);
            }
        }
        !complete
    }

    fn read(&self) {
        loop {
            self.shelf.bell.wait();
            let unread = std::mem::take(&mut *locked(&self.shelf.unread));
            for (id, picture) in unread {
                match opened(&picture) {
                    Ok(read) => self.order(|orders| orders.read.push((id, Arc::new(read)))),
                    Err(error) => tracing::debug!(%error, "a picture could not be read"),
                }
            }
        }
    }
}

impl Seat {
    fn newest(&mut self, waker: &Waker) -> Option<Arc<Picture>> {
        let mut newest = None;
        loop {
            let waiting = self.waiting.get_or_insert_with(|| {
                let mut pictures = self.pictures.clone();
                Box::pin(async move { pictures.changed().await.is_ok().then_some(pictures) })
            });
            match waiting.as_mut().poll(&mut Context::from_waker(waker)) {
                Poll::Pending => return newest,
                Poll::Ready(Some(mut pictures)) => {
                    newest = pictures.borrow_and_update().clone().or(newest);
                    self.pictures = pictures;
                    self.waiting = None;
                }
                Poll::Ready(None) => {
                    self.waiting = Some(Box::pin(std::future::pending()));
                    return newest;
                }
            }
        }
    }

    fn hand_out(&self, picture: &Picture, painted: Painted) {
        self.shown.send_replace(Some(Arc::new(Shown {
            painted,
            size: picture.shown_size(),
            held: picture.held,
            number: picture.number,
            taken: picture.taken,
        })));
    }
}

fn opened(picture: &Picture) -> Result<Picture> {
    let Pixels::Encoded(frame) = &picture.pixels else {
        return Ok(picture.clone());
    };
    let pixels = decoded(frame)?;
    let size = pixels.dimensions();
    let row = size.0 as usize * 4;
    let stride = row.next_multiple_of(ROW);
    let memory = Arc::new(Memory::with_rows(pixels.as_raw(), row, stride)?);
    Ok(Picture {
        pixels: Pixels::Rgba { memory, stride },
        size,
        ..picture.clone()
    })
}
