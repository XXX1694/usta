use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{env, process};

use super::PICTURE;
use super::probe;
use crate::error::DeviceError;
use crate::program::Program;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

static SHOTS: AtomicU64 = AtomicU64::new(0);
#[derive(Debug)]
pub(super) struct Camera {
    simctl: Program,
    udid: String,
    reaches_stdout: Option<bool>,
}

impl Camera {
    pub(super) fn of(simctl: Program, udid: &str) -> Self {
        Self {
            simctl,
            udid: udid.to_owned(),
            reaches_stdout: None,
        }
    }

    fn shoots_to_stdout(&mut self) -> bool {
        *self
            .reaches_stdout
            .get_or_insert_with(|| probe::screenshot_reaches_stdout(&self.simctl))
    }

    fn shot(&self, destination: &str) -> Result<Vec<u8>, DeviceError> {
        self.simctl.output(
            &["io", &self.udid, "screenshot", "--type=png", destination],
            PICTURE,
        )
    }

    fn shot_through_file(&self) -> Result<Vec<u8>, DeviceError> {
        let file = scratch_file();
        let taken = self.shot(&file.to_string_lossy());
        let read = taken.and_then(|_| Ok(fs::read(&file)?));
        let _ = fs::remove_file(&file);
        read
    }

    pub(super) fn taken(&mut self) -> Result<Vec<u8>, DeviceError> {
        if self.shoots_to_stdout() {
            match self.shot("-") {
                Ok(bytes) if is_png(&bytes) => return Ok(bytes),
                Ok(_) => {
                    tracing::debug!(
                        "simctl did not print a PNG, taking screenshots through a file"
                    );
                }
                Err(silent @ DeviceError::TimedOut(_)) => return Err(silent),
                Err(refused) => {
                    let saved = self.shot_through_file().ok().filter(|bytes| is_png(bytes));
                    let Some(bytes) = saved else {
                        return Err(refused);
                    };
                    tracing::debug!(%refused, "simctl could not print a screenshot, using a file");
                    self.reaches_stdout = Some(false);
                    return Ok(bytes);
                }
            }
            self.reaches_stdout = Some(false);
        }
        let bytes = self.shot_through_file()?;
        if !is_png(&bytes) {
            return Err(DeviceError::Parse(
                "simctl did not save a PNG image".to_owned(),
            ));
        }
        Ok(bytes)
    }
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&PNG_SIGNATURE)
}

fn scratch_file() -> PathBuf {
    let shot = SHOTS.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("usta-screenshot-{}-{shot}.png", process::id()))
}
