use std::future::pending;
use std::time::{Duration, Instant};

use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::runtime::Builder;
use tokio::time::sleep_until;

use super::installed::{Dialect, Stranger, Version};
use super::started::{Running, Trouble, started};
use super::wire::{Garbled, Told, Wire};
use super::{Decoder, Finds, NO_SCRCPY, Opens, Seen, Unreadable};
use crate::android::door::Shut;
use crate::android::link::Link;
use crate::android::live::{FOR_NOW, INSTEAD};
use crate::android::phone;
use crate::live::{Button, Feed, Grip, Pace, Picture, Source, StandIn, State, Wish};

const NAME: &str = "Phone stream";
const NOT_STARTED: &str = "scrcpy did not start on the phone";
const BROKE_OFF: &str = "The live stream of the phone broke off";
const TOO_OLD: &str = "This scrcpy is too old for Usta";
const TOO_NEW: &str = "This scrcpy is newer than Usta knows";
const FIRST_PICTURE: Duration = Duration::from_secs(12);
const SELDOM: Duration = Duration::from_millis(200);
const QUIET: Duration = Duration::from_secs(5);
const LOOKS_AGAIN: Duration = Duration::from_secs(1);
const ASLEEP: Duration = Duration::from_secs(3600);
const LONG_ENOUGH: Duration = Duration::from_secs(10);
const AFTERWARDS: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];
const PIECE: usize = 64 * 1024;

pub(super) struct Mirror {
    pub(super) link: Link,
    pub(super) stand_in: StandIn,
    pub(super) seen: Seen,
    pub(super) panel: Option<(i32, i32)>,
    pub(super) opens: Opens,
    pub(super) finds: Finds,
}

#[derive(Debug, thiserror::Error)]
enum Broke {
    #[error(transparent)]
    Lost(#[from] std::io::Error),
    #[error(transparent)]
    Garbled(#[from] Garbled),
    #[error(transparent)]
    Unreadable(#[from] Unreadable),
    #[error("the phone ended the stream")]
    Ended,
    #[error("no picture came")]
    Blind,
}

fn best() -> Source {
    let grip = Grip {
        fingers: 1,
        types: true,
        buttons: vec![Button::Home, Button::Back],
        ..Grip::default()
    };
    Source::best(NAME, grip)
}

impl Mirror {
    pub(super) fn run(self) {
        let mut tries = 0;
        let mut pause = Duration::ZERO;
        while self.is_wanted_after(pause) {
            let begun = Instant::now();
            let shut = match self.shows() {
                Ok(()) => {
                    self.stills_come_back(None);
                    (tries, pause) = (0, Duration::ZERO);
                    continue;
                }
                Err(shut) => shut,
            };
            if begun.elapsed() > LONG_ENOUGH {
                tries = 0;
            }
            let next = AFTERWARDS.get(tries).filter(|_| !shut.is_for_good);
            tries += 1;
            pause = next.copied().unwrap_or_default();
            let ending = if next.is_some() { FOR_NOW } else { INSTEAD };
            self.stills_come_back(Some(&format!("{shut}, {ending}")));
            if next.is_none() && !self.is_opened_anew() {
                return;
            }
        }
    }

    fn feed(&self) -> &Feed {
        self.stand_in.feed()
    }

    fn is_over(&self, wish: Wish) -> bool {
        wish.closed || self.feed().is_over()
    }

    fn stills_come_back(&self, why: Option<&str>) {
        self.seen.is(None);
        if let Some(why) = why {
            self.stand_in.says(why);
        }
        self.stand_in.steps_in();
    }

    fn is_wanted_after(&self, pause: Duration) -> bool {
        let due = Instant::now() + pause;
        loop {
            let wish = self.feed().wish();
            if self.is_over(wish) {
                return false;
            }
            let left = due.saturating_duration_since(Instant::now());
            if wish.pace == Pace::Paused {
                self.feed().rest(wish, ASLEEP);
            } else if matches!(self.feed().state(), State::Lost { .. }) {
                self.feed().rest(wish, LOOKS_AGAIN);
            } else if left.is_zero() {
                return true;
            } else {
                self.feed().rest(wish, left);
            }
        }
    }

    fn is_opened_anew(&self) -> bool {
        let known = self.feed().wish();
        let mut wish = known;
        loop {
            if self.is_over(wish) {
                return false;
            }
            if wish.pace == Pace::Paused || wish.restarts != known.restarts {
                return true;
            }
            wish = self.feed().rest(wish, ASLEEP);
        }
    }

    fn shows(&self) -> Result<(), Shut> {
        let installed = (self.finds)().ok_or_else(|| Shut::for_good(NO_SCRCPY))?;
        let restarts = self.feed().wish().restarts;
        let is_unwanted = || {
            let wish = self.feed().wish();
            self.is_over(wish) || wish.pace == Pace::Paused || wish.restarts != restarts
        };
        let mut version = installed.version();
        if version != Version::unknown() {
            understood(&version)?;
        }
        let begin =
            |version: &Version| started(&self.link, &installed.server, version, &is_unwanted);
        let mut running = begin(&version);
        if let Err(Trouble::OtherVersion(told)) = running {
            tracing::debug!(%told, "the scrcpy server is of another version than thought");
            version = told;
            understood(&version)?;
            running = begin(&version);
        }
        let running = match running {
            Ok(running) => running,
            Err(Trouble::Unwanted) => return Ok(()),
            Err(error) => {
                tracing::warn!(%error, "no live stream of a phone");
                return Err(Shut::for_now(NOT_STARTED));
            }
        };
        let dialect = understood(&version)?;
        let runtime = Builder::new_current_thread().enable_all().build();
        let played = runtime
            .map_err(Broke::from)
            .and_then(|runtime| runtime.block_on(self.plays(running, dialect, restarts)));
        played.map_err(|error| {
            tracing::warn!(%error, "the live stream of a phone broke off");
            Shut::for_now(BROKE_OFF)
        })
    }

    async fn plays(&self, running: Running, dialect: Dialect, restarts: u32) -> Result<(), Broke> {
        let mut screen = Screen {
            mirror: self,
            decoder: (self.opens)(),
            wire: Wire::speaking(dialect),
            newest: None,
            size: None,
            panel: self.panel,
            shown_at: None,
        };
        running.pictures.set_nonblocking(true)?;
        let mut pictures = TcpStream::from_std(running.pictures)?;
        let mut wishes = self.feed().wishes();
        let blind_at = Instant::now() + FIRST_PICTURE;
        let mut leaves_at = None;
        loop {
            let wish = *wishes.borrow_and_update();
            if self.is_over(wish) || wish.restarts != restarts {
                return Ok(());
            }
            leaves_at = match wish.pace {
                Pace::Paused => leaves_at.or_else(|| Some(Instant::now() + QUIET)),
                Pace::Low | Pace::Full => None,
            };
            let due = screen.due(wish.pace);
            if due.is_some_and(|due| due <= Instant::now()) {
                screen.shows_the_newest();
                continue;
            }
            screen.wire.heard().reserve(PIECE);
            tokio::select! {
                changed = wishes.changed() => if changed.is_err() {
                    return Ok(());
                },
                read = pictures.read_buf(screen.wire.heard()) => match read? {
                    0 => return Err(Broke::Ended),
                    _ => screen.reads()?,
                },
                () = at(due) => {}
                () = at(leaves_at) => return Ok(()),
                () = at(Some(blind_at)), if screen.shown_at.is_none() && leaves_at.is_none() => {
                    return Err(Broke::Blind);
                }
            }
        }
    }
}

async fn at(moment: Option<Instant>) {
    match moment {
        Some(moment) => sleep_until(moment.into()).await,
        None => pending().await,
    }
}

fn understood(version: &Version) -> Result<Dialect, Shut> {
    version.dialect().map_err(|reason| {
        tracing::debug!(%version, "the version of the scrcpy");
        tracing::info!(?reason, "a scrcpy that Usta does not speak with");
        Shut::for_good(match reason {
            Stranger::TooOld => TOO_OLD,
            Stranger::TooNew => TOO_NEW,
        })
    })
}

struct Screen<'a> {
    mirror: &'a Mirror,
    decoder: Box<dyn Decoder>,
    wire: Wire,
    newest: Option<Picture>,
    size: Option<(u32, u32)>,
    panel: Option<(i32, i32)>,
    shown_at: Option<Instant>,
}

impl Screen<'_> {
    fn due(&self, pace: Pace) -> Option<Instant> {
        self.newest.as_ref()?;
        let now = Instant::now();
        match (pace, self.shown_at) {
            (Pace::Paused, _) => None,
            (Pace::Low, Some(shown_at)) => Some(shown_at + SELDOM),
            (Pace::Low, None) | (Pace::Full, _) => Some(now),
        }
    }

    fn reads(&mut self) -> Result<(), Broke> {
        while let Some(told) = self.wire.next()? {
            match told {
                Told::Size(width, height) => {
                    tracing::debug!(width, height, "the video of a phone has a size");
                }
                Told::Settings(bytes) => self.decoder.settings(&bytes)?,
                Told::Frame { bytes, .. } => {
                    if let Some(picture) = self.decoder.picture(&bytes)? {
                        self.newest = Some(picture);
                    }
                }
            }
        }
        Ok(())
    }

    fn shows_the_newest(&mut self) {
        let Some(picture) = self.newest.take() else {
            return;
        };
        let size = picture.size;
        let is_another = self.size.replace(size) != Some(size);
        if is_another {
            self.is_seen(size);
        }
        if self.shown_at.replace(Instant::now()).is_none() {
            self.mirror.stand_in.steps_aside(best());
        }
        self.mirror.feed().show(picture);
        if is_another {
            self.panel = phone::panel(&self.mirror.link).or(self.panel);
            self.is_seen(size);
        }
    }

    fn is_seen(&self, size: (u32, u32)) {
        let lying = self.panel.map(|panel| lying_like(panel, size));
        self.mirror.seen.is(lying);
    }
}

fn lying_like((one, other): (i32, i32), (width, height): (u32, u32)) -> (i32, i32) {
    let (short, long) = (one.min(other), one.max(other));
    if width > height {
        (long, short)
    } else {
        (short, long)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_touch_is_measured_on_the_screen_as_it_lies() {
        assert_eq!(lying_like((1080, 2400), (864, 1920)), (1080, 2400));
        assert_eq!(lying_like((1080, 2400), (1920, 864)), (2400, 1080));
        assert_eq!(lying_like((2560, 1600), (800, 1280)), (1600, 2560));
    }
}
