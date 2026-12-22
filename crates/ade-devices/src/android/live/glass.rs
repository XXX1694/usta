use std::fs::File;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use tempfile::TempPath;
use tokio::time::sleep_until;

use crate::android::controller::{Controller, Told, told_in};
use crate::android::grpc::{Fault, Incoming, in_time};
use crate::live::{Memory, Pace, Picture};

const ROOM: usize = 4096 * 4096 * BYTES;
const BYTES: usize = 4;
const NAME: &str = "usta-screen-";
const FIRST_PICTURE: Duration = Duration::from_secs(5);
const SMALL: u32 = 960;
const SELDOM: Duration = Duration::from_millis(200);
const OLDEST: Duration = Duration::from_secs(1);

pub(super) struct Glass {
    stream: Incoming,
    file: File,
    path: Option<TempPath>,
    memory: Option<Arc<Memory>>,
    newest: Option<Told>,
    every: Duration,
    due: Instant,
}

impl Glass {
    pub(super) async fn open(controller: &Controller, pace: Pace) -> Result<Self, Fault> {
        let (most, every) = match pace {
            Pace::Full => (0, Duration::ZERO),
            Pace::Low | Pace::Paused => (SMALL, SELDOM),
        };
        let (file, path) = tempfile::Builder::new()
            .prefix(NAME)
            .tempfile()?
            .into_parts();
        file.set_len(ROOM as u64)?;
        let handle = format!("file://{}", path.canonicalize()?.display());
        let opening = async {
            let mut glass = Self {
                stream: controller.pictures(most, &handle).await?,
                file,
                path: Some(path),
                memory: None,
                newest: None,
                every,
                due: Instant::now(),
            };
            let first = glass.stream.next().await?;
            glass.hear(first)?;
            Ok(glass)
        };
        in_time(opening, FIRST_PICTURE).await
    }

    pub(super) async fn next(&mut self) -> Result<(Picture, Told), Fault> {
        loop {
            if self.newest.is_some() && Instant::now() >= self.due {
                self.due = Instant::now() + self.every;
                if let Some(told) = self.newest.take() {
                    return Ok((self.picture(&told)?, told));
                }
            }
            tokio::select! {
                message = self.stream.next() => self.hear(message?)?,
                () = sleep_until(self.due.into()), if self.newest.is_some() => {}
            }
        }
    }

    fn hear(&mut self, message: Option<Bytes>) -> Result<(), Fault> {
        let message = message.ok_or_else(|| Fault::Silent("the pictures ended".to_owned()))?;
        self.path = None;
        let told = told_in(&message)?;
        if told.size.0 > 0 && told.size.1 > 0 {
            self.newest = Some(told);
        }
        Ok(())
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
