mod bar;
mod body;
#[cfg(target_os = "macos")]
mod buffer;
mod cursor;
mod curtain;
mod draw;
mod ears;
#[cfg(target_os = "macos")]
mod filter;
mod flat;
mod glance;
mod holder;
mod input;
#[cfg(target_os = "macos")]
mod metal;
mod painter;
mod passing;
mod plain;
mod pointing;
mod room;
mod screen;
mod table;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
mod touches;
mod typing;
mod worker;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use ade_devices::live::{Live, Turn};
use gpui_kit::{App, Bounds, KeyBinding, NoAction, Pixels, RenderImage, Window};
use tokio::sync::watch;

pub use body::Family;
pub use cursor::Cursors;
pub use curtain::{Curtain, Hung, curtain};
pub use flat::{Print, flat};
use glance::Glance;
pub(crate) use holder::Helper;
use painter::Painter;
pub use pointing::{Pick, Pointed, Pointing};
pub(crate) use pointing::{TakesOff, is_a_look, name_and_kind_of_an_element, name_of_an_element};
pub use screen::Screen;
pub use touches::Touches;
use worker::{Aim, Desk, Face, Trouble};

const KEY_CONTEXT: &str = "LiveScreen";

static BEST: OnceLock<Glass> = OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(1);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys(crate::closed::open_bindings([
        KeyBinding::new("tab", NoAction, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-tab", NoAction, Some(KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", NoAction, Some(KEY_CONTEXT)),
    ]));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Best,
    Plain,
}

pub type Hides = Arc<dyn Fn(Instant) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct Glass {
    desk: Arc<Desk>,
}

pub struct Pane {
    id: u64,
    desk: Arc<Desk>,
    family: Family,
    aimed: Option<(u32, u32)>,
    face: Face,
}

#[derive(Clone)]
enum Painted {
    #[cfg(target_os = "macos")]
    Buffer(buffer::Buffer),
    Image(Arc<RenderImage>),
}

pub struct Shown {
    painted: Painted,
    size: (u32, u32),
    held: Turn,
    number: u64,
    taken: Instant,
}

impl Glass {
    pub fn best() -> Self {
        BEST.get_or_init(|| Self::through(Way::Best)).clone()
    }

    pub fn through(way: Way) -> Self {
        Self {
            desk: Desk::start(move || Painter::of(way)),
        }
    }

    pub fn face(&self, live: &Live, family: Family) -> Pane {
        self.opened(live, family, Arc::new(|_| false))
    }

    pub fn face_until(&self, live: &Live, platform: &str, hides: Hides) -> Pane {
        self.opened(live, Family::of(platform), hides)
    }

    fn opened(&self, live: &Live, family: Family, hides: Hides) -> Pane {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        Pane {
            id,
            face: self.desk.open(id, live.pictures(), family, hides),
            desk: Arc::clone(&self.desk),
            family,
            aimed: None,
        }
    }
}

impl Pane {
    pub fn aim(&mut self, room: (u32, u32)) {
        if self.aimed == Some(room) {
            return;
        }
        self.aimed = Some(room);
        let family = self.family;
        self.desk.aim(self.id, Aim { room, family });
    }

    pub fn shown(&self) -> watch::Receiver<Option<Arc<Shown>>> {
        self.face.shown.clone()
    }

    fn trouble(&self) -> watch::Receiver<Trouble> {
        self.face.trouble.clone()
    }

    pub fn latest(&self) -> Option<Arc<Shown>> {
        self.face.shown.borrow().clone()
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.desk.close(self.id);
    }
}

impl Shown {
    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn taken(&self) -> Instant {
        self.taken
    }

    pub fn image(&self) -> Option<Arc<RenderImage>> {
        match &self.painted {
            Painted::Image(image) => Some(Arc::clone(image)),
            #[cfg(target_os = "macos")]
            Painted::Buffer(_) => None,
        }
    }

    fn glance(&self) -> Option<Glance> {
        match &self.painted {
            #[cfg(target_os = "macos")]
            Painted::Buffer(buffer) => buffer.glance(),
            Painted::Image(image) => {
                let size = image.size(0);
                let sides = (size.width.0 as usize, size.height.0 as usize);
                let bytes = image.as_bytes(0)?;
                let green = |x: usize, y: usize| bytes.get((y * sides.0 + x) * 4 + 1);
                Some(Glance::of(sides, |x, y| {
                    green(x, y).copied().unwrap_or_default()
                }))
            }
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        match &self.painted {
            #[cfg(target_os = "macos")]
            Painted::Buffer(buffer) => buffer.paint(bounds, window),
            Painted::Image(image) => {
                let corners = gpui_kit::Corners::default();
                let image = Arc::clone(image);
                if let Err(error) = window.paint_image(bounds, bounds, corners, image, 0, false) {
                    tracing::debug!(%error, "a live picture was not painted");
                }
            }
        }
    }
}
