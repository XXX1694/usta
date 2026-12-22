use std::fs::File;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tempfile::TempPath;
use tokio::time::sleep_until;

use crate::android::controller::{Controller, Told, told_in};
use crate::android::grpc::{Fault, Incoming, in_time};
use crate::live::{Memory, Pace, Picture};

const ROOM: usize = 4096 * 4096 * BYTES;
const BYTES: usize = 4;
const NAME: &str = "usta-screen-";
const FIRST_PICTURE: Duration = Duration::from_secs(12);
const SMALL: u32 = 960;
const ROWS_OF: u32 = 4;
const AS_TALL_AS_IT_IS: u32 = 4;
const SELDOM: Duration = Duration::from_millis(200);
const OLDEST: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    AtMost(u32),
    Wide { width: u32, sideways: bool },
}

impl Wanted {
    fn of(pace: Pace) -> Self {
        match pace {
            Pace::Full => Wanted::AtMost(0),
            Pace::Low | Pace::Paused => Wanted::AtMost(SMALL),
        }
    }

    fn sides(self) -> (u32, u32) {
        match self {
            Wanted::AtMost(side) => (side, side),
            Wanted::Wide { width, .. } => (width, width * AS_TALL_AS_IT_IS),
        }
    }

    fn after(self, told: &Told, pace: Pace) -> Option<Self> {
        let is_sideways = told.held.is_sideways();
        match self {
            Wanted::Wide { sideways, .. } if sideways != is_sideways => Some(Self::of(pace)),
            Wanted::AtMost(_) if !told.size.0.is_multiple_of(ROWS_OF) => Some(Wanted::Wide {
                width: (told.size.0 / ROWS_OF * ROWS_OF).max(ROWS_OF),
                sideways: is_sideways,
            }),
            _ => None,
        }
    }
}

struct Sheet {
    stream: Incoming,
    file: File,
    path: Option<TempPath>,
    memory: Option<Arc<Memory>>,
}

pub(super) struct Glass {
    controller: Controller,
    pace: Pace,
    wanted: Wanted,
    sheet: Sheet,
    newest: Option<Told>,
    every: Duration,
    due: Instant,
}

impl Sheet {
    async fn open(controller: &Controller, wanted: Wanted) -> Result<Self, Fault> {
        let (file, path) = tempfile::Builder::new()
            .prefix(NAME)
            .tempfile()?
            .into_parts();
        file.set_len(ROOM as u64)?;
        let handle = format!("file://{}", path.canonicalize()?.display());
        Ok(Self {
            stream: controller.pictures(wanted.sides(), &handle).await?,
            file,
            path: Some(path),
            memory: None,
        })
    }

    async fn heard(&mut self) -> Result<Told, Fault> {
        let message = self.stream.next().await?;
        let message = message.ok_or_else(|| Fault::Silent("the pictures ended".to_owned()))?;
        self.path = None;
        told_in(&message)
    }

    fn picture(&mut self, told: &Told) -> Result<Picture, Fault> {
        let stride = told.size.0 as usize * BYTES;
        let length = stride * told.size.1 as usize;
        if length > ROOM {
            return Err(Fault::Silent("a screen larger than its file".to_owned()));
        }
        let memory = match &self.memory {
            Some(memory) if memory.bytes().len() == length => Arc::clone(memory),
            _ => Arc::new(Memory::of_file(&self.file, length)?),
        };
        self.memory = Some(Arc::clone(&memory));
        let picture = Picture::rgba(memory, told.size, stride)
            .map_err(|error| Fault::Silent(error.to_string()))?;
        Ok(picture
            .already_turned(told.held)
            .overwritten()
            .taken_at(moment(told.taken_us)))
    }
}

impl Glass {
    pub(super) async fn open(controller: &Controller, pace: Pace) -> Result<Self, Fault> {
        let wanted = Wanted::of(pace);
        let mut glass = Self {
            controller: controller.clone(),
            pace,
            wanted,
            sheet: in_time(Sheet::open(controller, wanted), FIRST_PICTURE).await?,
            newest: None,
            every: match pace {
                Pace::Full => Duration::ZERO,
                Pace::Low | Pace::Paused => SELDOM,
            },
            due: Instant::now(),
        };
        let first = in_time(glass.sheet.heard(), FIRST_PICTURE).await?;
        glass.take_in(first).await?;
        Ok(glass)
    }

    pub(super) async fn next(&mut self) -> Result<(Picture, Told), Fault> {
        loop {
            if Instant::now() >= self.due
                && let Some(told) = self.newest.take()
            {
                self.due = Instant::now() + self.every;
                return Ok((self.sheet.picture(&told)?, told));
            }
            tokio::select! {
                told = self.sheet.heard() => self.take_in(told?).await?,
                () = sleep_until(self.due.into()), if self.newest.is_some() => {}
            }
        }
    }

    async fn take_in(&mut self, mut told: Told) -> Result<(), Fault> {
        while let Some(wanted) = self.wanted.after(&told, self.pace) {
            let mut sheet = in_time(Sheet::open(&self.controller, wanted), FIRST_PICTURE).await?;
            told = in_time(sheet.heard(), FIRST_PICTURE).await?;
            self.sheet = sheet;
            self.wanted = wanted;
        }
        if told.size.0 > 0 && told.size.1 > 0 {
            self.newest = Some(told);
        }
        Ok(())
    }
}

fn moment(taken_us: u64) -> Instant {
    let now = Instant::now();
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| since.checked_sub(Duration::from_micros(taken_us)))
        .filter(|age| *age < OLDEST)
        .and_then(|age| now.checked_sub(age))
        .unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Turn;

    fn told(size: (u32, u32), held: Turn) -> Told {
        Told {
            size,
            held,
            taken_us: 0,
        }
    }

    #[test]
    fn rows_that_metal_cannot_read_are_asked_for_again_a_little_narrower() {
        let native = Wanted::of(Pace::Full);
        let upright = told((1081, 2400), Turn::Upright);
        assert_eq!(
            native.after(&told((1280, 2856), Turn::Upright), Pace::Full),
            None
        );
        let narrower = native.after(&upright, Pace::Full);
        let expected = Wanted::Wide {
            width: 1080,
            sideways: false,
        };
        assert_eq!(narrower, Some(expected));
        assert_eq!(expected.sides(), (1080, 4320));
        assert_eq!(
            expected.after(&told((1080, 2398), Turn::Upright), Pace::Full),
            None
        );
        let turned = told((1080, 486), Turn::Quarter);
        assert_eq!(expected.after(&turned, Pace::Full), Some(native));
    }
}
