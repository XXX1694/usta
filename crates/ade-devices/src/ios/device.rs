use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::program::Program;
use crate::tree::{Bounds, Node};

use super::ui::parse_ui;
use super::{AXE_HINT, QUICK, SLOW, input, probe};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

static SHOTS: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub struct IosDevice {
    simctl: Program,
    axe: Option<Program>,
    udid: String,
    snapshot: Option<Node>,
    shoots_to_stdout: Option<bool>,
    size: Option<(i32, i32)>,
}

impl IosDevice {
    pub(super) fn over(simctl: Program, axe: Option<Program>, udid: String) -> Self {
        Self {
            simctl,
            axe,
            udid,
            snapshot: None,
            shoots_to_stdout: None,
            size: None,
        }
    }

    fn axe_program(&self) -> Result<&Program, DeviceError> {
        self.axe
            .as_ref()
            .ok_or_else(|| DeviceError::missing("axe", AXE_HINT))
    }

    fn axe(&self, words: &[&str], patience: Duration) -> Result<String, DeviceError> {
        let args: Vec<&str> = words
            .iter()
            .copied()
            .chain(["--udid", self.udid.as_str()])
            .collect();
        self.axe_program()?.text(&args, patience)
    }

    fn point_of(&self, target: &Target) -> Result<(i32, i32), DeviceError> {
        let reference = match target {
            Target::Point { x, y } => return Ok((*x, *y)),
            Target::Element(reference) => reference,
        };
        let element = self
            .snapshot
            .as_ref()
            .filter(|_| !reference.is_empty())
            .and_then(|tree| tree.find(reference))
            .ok_or_else(|| DeviceError::NoSuchElement(reference.clone()))?;
        element
            .bounds
            .filter(|bounds| !bounds.is_empty())
            .map(Bounds::center)
            .ok_or_else(|| DeviceError::NotOnScreen(reference.clone()))
    }

    fn shoots_to_stdout(&mut self) -> bool {
        *self
            .shoots_to_stdout
            .get_or_insert_with(|| probe::screenshot_reaches_stdout(&self.simctl))
    }

    fn shot(&self, destination: &str) -> Result<Vec<u8>, DeviceError> {
        self.simctl.output(
            &["io", &self.udid, "screenshot", "--type=png", destination],
            SLOW,
        )
    }

    fn shot_through_file(&self) -> Result<Vec<u8>, DeviceError> {
        let file = scratch_file();
        let taken = self.shot(&file.to_string_lossy());
        let read = taken.and_then(|_| Ok(fs::read(&file)?));
        let _ = fs::remove_file(&file);
        read
    }
}

impl Device for IosDevice {
    fn platform(&self) -> &'static str {
        "ios"
    }

    fn label(&self) -> String {
        self.udid.clone()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        let target = target.trim();
        let verb = input::opening(target)?;
        self.simctl
            .text(&[verb, &self.udid, target], SLOW)
            .map(drop)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let tree = parse_ui(&self.axe(&["describe-ui"], SLOW)?)?;
        self.snapshot = Some(tree.clone());
        Ok(tree.compact())
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        if let Some(size) = self.size {
            return Ok(size);
        }
        let tree = parse_ui(&self.axe(&["describe-ui"], SLOW)?)?;
        let size = tree
            .extent()
            .ok_or_else(|| DeviceError::Parse("describe-ui gave the screen no size".to_owned()))?;
        self.size = Some(size);
        Ok(size)
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.axe_program()?;
        let (x, y) = self.point_of(target)?;
        self.axe(&["tap", "-x", &x.to_string(), "-y", &y.to_string()], QUICK)
            .map(drop)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.axe_program()?;
        if let Some(reference) = into {
            self.tap(&Target::Element(reference.to_owned()))?;
        }
        if text.is_empty() {
            return Ok(());
        }
        if text.starts_with('-') {
            let words = ["type", "--udid", self.udid.as_str(), "--", text];
            return self.axe_program()?.text(&words, SLOW).map(drop);
        }
        self.axe(&["type", text], SLOW).map(drop)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        let words = input::keystroke(key)?;
        self.axe(&words, QUICK).map(drop)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        let ends = [from.0, from.1, to.0, to.1].map(|number| number.to_string());
        let [x1, y1, x2, y2] = &ends;
        let words = [
            "swipe",
            "--start-x",
            x1,
            "--start-y",
            y1,
            "--end-x",
            x2,
            "--end-y",
            y2,
        ];
        self.axe(&words, QUICK).map(drop)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        if self.shoots_to_stdout() {
            match self.shot("-") {
                Ok(bytes) if is_png(&bytes) => return Ok(Frame::png(bytes)),
                Ok(_) => {
                    tracing::debug!(
                        "simctl did not print a PNG, taking screenshots through a file"
                    );
                }
                Err(refused) => {
                    let saved = self.shot_through_file().ok().filter(|bytes| is_png(bytes));
                    let Some(bytes) = saved else {
                        return Err(refused);
                    };
                    tracing::debug!(%refused, "simctl could not print a screenshot, using a file");
                    self.shoots_to_stdout = Some(false);
                    return Ok(Frame::png(bytes));
                }
            }
            self.shoots_to_stdout = Some(false);
        }
        let bytes = self.shot_through_file()?;
        if !is_png(&bytes) {
            return Err(DeviceError::Parse(
                "simctl did not save a PNG image".to_owned(),
            ));
        }
        Ok(Frame::png(bytes))
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&PNG_SIGNATURE)
}

fn scratch_file() -> PathBuf {
    let shot = SHOTS.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("usta-screenshot-{}-{shot}.png", process::id()))
}
