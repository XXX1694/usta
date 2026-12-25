mod face;
mod kinds;
mod line;
mod walk;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Area, Live, Picture, Place};
use ade_devices::{Part, Sketch};
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Context, Entity, EventEmitter, FocusHandle, Pixels, Point, SharedString, Task, Window,
};
use tokio::sync::watch;

use super::draw::Shared;
use super::glance::Glance;
use super::{Screen, Shown};
use crate::motion::{now, opened};
use crate::shortcuts::FocusComposer;
use crate::tokens::cursor::pointing as shape;

pub(crate) use self::kinds::{kind_of, name_of_an_element};

pub type Reader = Arc<dyn Fn() -> Result<Sketch, String> + Send + Sync>;

pub struct Pick {
    pub sketch: Arc<Sketch>,
    pub at: usize,
    pub picture: Arc<Picture>,
    pub from: Option<Bounds<Pixels>>,
}

pub enum Pointed {
    At(Pick),
    Over,
}

impl EventEmitter<Pointed> for Pointing {}

struct Framed {
    at: usize,
    from: Option<Area>,
    since: Instant,
}

pub struct Pointing {
    key: String,
    live: Live,
    laid: Shared,
    pictures: watch::Receiver<Option<Arc<Shown>>>,
    reader: Option<Reader>,
    focus: FocusHandle,
    is_on: bool,
    sketch: Option<Arc<Sketch>>,
    looked_like: Option<Glance>,
    over: Option<Place>,
    framed: Option<Framed>,
    clicked: Option<Place>,
    trouble: Option<SharedString>,
    reading: Option<Task<()>>,
    origin: Rc<Cell<Option<Point<Pixels>>>>,
}

impl Pointing {
    pub(super) fn over(
        key: &str,
        live: &Live,
        laid: Shared,
        pictures: watch::Receiver<Option<Arc<Shown>>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        cx.on_blur(&focus, window, |this, window, cx| {
            if window.is_window_active() {
                this.ends(cx);
            }
        })
        .detach();
        Self {
            key: key.to_owned(),
            live: live.clone(),
            laid,
            pictures,
            reader: None,
            focus,
            is_on: false,
            sketch: None,
            looked_like: None,
            over: None,
            framed: None,
            clicked: None,
            trouble: None,
            reading: None,
            origin: Rc::default(),
        }
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn can_read(&self) -> bool {
        self.reader.is_some()
    }

    pub fn reads_with(&mut self, reader: Reader) {
        self.reader = Some(reader);
    }

    pub fn begins(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_on || self.reader.is_none() {
            return;
        }
        self.is_on = true;
        self.focus.focus(window, cx);
        self.read_after(Duration::ZERO, cx);
        cx.notify();
    }

    pub fn ends(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.is_on) {
            return;
        }
        self.sketch = None;
        self.looked_like = None;
        self.framed = None;
        self.clicked = None;
        self.trouble = None;
        self.reading = None;
        cx.emit(Pointed::Over);
        cx.notify();
    }

    fn leaves(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ends(cx);
        window.dispatch_action(Box::new(FocusComposer), cx);
    }

    fn glance(&self) -> Option<Glance> {
        self.pictures.borrow().as_ref()?.glance()
    }

    fn has_moved_since(&self, before: Option<&Glance>) -> bool {
        let now = self.glance();
        before
            .zip(now)
            .is_some_and(|(before, now)| before.share_changed(&now) > shape::ANOTHER)
    }

    fn read_after(&mut self, pause: Duration, cx: &mut Context<Self>) {
        let Some(reader) = self.reader.clone().filter(|_| self.reading.is_none()) else {
            return;
        };
        self.reading = Some(cx.spawn(async move |this, cx| {
            if !pause.is_zero() {
                cx.background_executor().timer(pause).await;
            }
            let Ok(before) = this.update(cx, |this, _| this.glance()) else {
                return;
            };
            let read = cx.background_spawn(async move { reader() }).await;
            this.update(cx, |this, cx| this.has_read(before, read, cx))
                .ok();
        }));
    }

    fn has_read(
        &mut self,
        before: Option<Glance>,
        read: Result<Sketch, String>,
        cx: &mut Context<Self>,
    ) {
        self.reading = None;
        if !self.is_on {
            return;
        }
        let moved = self.has_moved_since(before.as_ref());
        self.looked_like = before.or_else(|| self.glance());
        match read {
            Ok(sketch) => {
                self.trouble = None;
                self.framed = None;
                self.sketch = Some(Arc::new(sketch));
                self.follows_the_pointer(cx);
            }
            Err(why) => {
                self.sketch = None;
                self.framed = None;
                self.trouble = Some(why.into());
            }
        }
        let clicked = self.clicked.take().filter(|_| !moved);
        if moved {
            self.read_after(shape::LOOKS_AGAIN, cx);
        } else if let Some(at) = clicked.and_then(|place| self.sketch.as_ref()?.at(place)) {
            self.picks(at, cx);
        }
        cx.notify();
    }

    pub(super) fn look_again(&mut self, cx: &mut Context<Self>) {
        if !self.is_on || !self.has_moved_since(self.looked_like.as_ref()) {
            return;
        }
        self.sketch = None;
        self.framed = None;
        self.read_after(shape::LOOKS_AGAIN, cx);
        cx.notify();
    }

    fn picks(&mut self, at: usize, cx: &mut Context<Self>) {
        let picture = self.live.pictures().borrow().clone();
        let Some((sketch, picture)) = self.sketch.clone().zip(picture) else {
            return;
        };
        let frame = sketch.frame_of(at, picture.shown_size());
        let from = self.laid.get().zip(frame);
        cx.emit(Pointed::At(Pick {
            from: from.map(|(laid, area)| face::cut_out(&laid, area)),
            sketch,
            at,
            picture,
        }));
        self.ends(cx);
    }

    fn frames(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        if self.framed.as_ref().map(|framed| framed.at) == at {
            return;
        }
        let now = now(cx);
        let from = self.framed_area(now, cx.reduce_motion());
        self.framed = at.map(|at| Framed {
            at,
            from,
            since: now,
        });
        cx.notify();
    }

    pub fn part(&self) -> Option<&Part> {
        let framed = self.framed.as_ref()?;
        self.sketch.as_ref()?.part(framed.at)
    }

    fn framed_area(&self, now: Instant, stands: bool) -> Option<Area> {
        let framed = self.framed.as_ref()?;
        let to = self.part()?.area;
        let share = match stands {
            true => 1.0,
            false => opened(now.saturating_duration_since(framed.since)),
        };
        let from = framed.from.unwrap_or(to);
        let between = |from: f32, to: f32| from + (to - from) * share;
        Some(Area {
            left: between(from.left, to.left),
            top: between(from.top, to.top),
            width: between(from.width, to.width),
            height: between(from.height, to.height),
        })
    }
}

impl Screen {
    pub fn pointing(&self) -> &Entity<Pointing> {
        &self.pointing
    }

    pub fn can_be_pointed_at(&self, cx: &gpui_kit::App) -> bool {
        self.can_be_touched() && self.is_filled() && self.pointing.read(cx).can_read()
    }
}
