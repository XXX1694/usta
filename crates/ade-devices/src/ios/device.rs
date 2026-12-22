use std::env;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process;
#[cfg(target_os = "macos")]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;

use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::Area;
use crate::program::Program;
use crate::tree::{Bounds, Node};

#[cfg(target_os = "macos")]
use super::clipboard::Clipboard;
use super::hollow::{fill, hollow_elements, questions};
#[cfg(target_os = "macos")]
use super::live;
use super::panel::{Panel, in_plain_words, parse_panel, upright};
use super::tidy::tidy;
use super::ui::{parse_ui, read_page, tree_of};
use super::{AXE_HINT, PICTURE, QUICK, SLOW, Simctl, input, probe};
#[cfg(target_os = "macos")]
use crate::live::Live;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
const OFF: &str = "is not booted";

static SHOTS: AtomicU64 = AtomicU64::new(0);

pub struct IosDevice {
    simctl: Program,
    axe: Option<Program>,
    #[cfg(target_os = "macos")]
    tools: Simctl,
    #[cfg(target_os = "macos")]
    clipboard: Clipboard,
    #[cfg(target_os = "macos")]
    live: OnceLock<Live>,
    udid: String,
    snapshot: Option<Node>,
    shoots_to_stdout: Option<bool>,
}

impl fmt::Debug for IosDevice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("IosDevice")
            .field("udid", &self.udid)
            .finish_non_exhaustive()
    }
}

impl IosDevice {
    pub(super) fn over(tools: Simctl, udid: String) -> Self {
        Self {
            simctl: tools.simctl.clone(),
            axe: tools.axe.clone(),
            #[cfg(target_os = "macos")]
            clipboard: tools.clipboard_of(&udid),
            #[cfg(target_os = "macos")]
            live: OnceLock::new(),
            #[cfg(target_os = "macos")]
            tools,
            udid,
            snapshot: None,
            shoots_to_stdout: None,
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn sharing(mut self, clipboard: Clipboard) -> Self {
        self.clipboard = clipboard;
        self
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

    fn look_into(&self, page: &mut Value) {
        let hollow = hollow_elements(page);
        if hollow.is_empty() {
            return;
        }
        let asked = questions(&hollow);
        let answers = self
            .axe_program()
            .and_then(|axe| axe.fed(&["serve", "--udid", &self.udid], &asked, SLOW));
        match answers {
            Ok(answers) => fill(hollow, &answers),
            Err(error) => tracing::debug!(%error, "axe could not look into the empty elements"),
        }
    }

    fn panel(&self) -> Result<Panel, DeviceError> {
        let words = ["--output", "json", "displays", "--udid", self.udid.as_str()];
        let said = self.axe_program()?.text(&words, QUICK);
        parse_panel(&said.map_err(in_plain_words)?)
    }

    fn rotation(&self) -> Result<u32, DeviceError> {
        match self.panel() {
            Ok(panel) => Ok(panel.rotation),
            Err(error) if is_off(&error) => Err(error),
            Err(_) => Ok(0),
        }
    }

    fn keyed(&self, text: &str) -> Result<(), DeviceError> {
        let words = ["type", "--stdin", "--udid", self.udid.as_str()];
        self.axe_program()?.fed(&words, text, SLOW).map(drop)
    }

    fn pasted(&self, text: &str) -> Result<(), DeviceError> {
        let press = || self.axe(&input::PASTE, QUICK).map(drop);
        #[cfg(target_os = "macos")]
        return self.clipboard.paste(text, press);
        #[cfg(not(target_os = "macos"))]
        return self
            .simctl
            .fed(&["pbcopy", &self.udid], text, QUICK)
            .and_then(|_| press());
    }

    fn is_missing(&self, bundle: &str) -> bool {
        self.simctl
            .text(&["get_app_container", &self.udid, bundle], QUICK)
            .is_err_and(|error| input::has_no_container(&error))
    }

    fn shoots_to_stdout(&mut self) -> bool {
        *self
            .shoots_to_stdout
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

    fn taken(&mut self) -> Result<Vec<u8>, DeviceError> {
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
                    self.shoots_to_stdout = Some(false);
                    return Ok(bytes);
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
        Ok(bytes)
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
        let Err(error) = self.simctl.text(&[verb, &self.udid, target], SLOW) else {
            return Ok(());
        };
        if verb == input::LAUNCH && self.is_missing(target) {
            return Err(DeviceError::Refused(format!(
                "no app with the bundle identifier {target} is installed on this simulator"
            )));
        }
        Err(input::unopened(target, error))
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let mut page = read_page(&self.axe(&["describe-ui"], SLOW)?)?;
        self.look_into(&mut page);
        let tree = tree_of(&page)?;
        self.snapshot = Some(tree.clone());
        Ok(tidy(tree.compact()))
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        match self.panel() {
            Ok(panel) => return Ok(panel.size),
            Err(error) if is_off(&error) => return Err(error),
            Err(error) => tracing::debug!(%error, "axe did not name the active screen"),
        }
        let tree = parse_ui(&self.axe(&["describe-ui"], SLOW)?)?;
        tree.extent()
            .ok_or_else(|| DeviceError::Parse("describe-ui gave the screen no size".to_owned()))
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
        let typed = match self.keyed(text) {
            Err(error) if input::has_no_key(&error) => self.pasted(text),
            typed => typed,
        };
        typed.map_err(|error| error.without(text))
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
        let rotation = self.rotation()?;
        let taken = self.taken()?;
        upright(taken, rotation).map(Frame::png)
    }

    #[cfg(target_os = "macos")]
    fn live(&self) -> Option<Live> {
        let open = || live::open(&self.tools, &self.udid, self.clipboard.clone());
        Some(self.live.get_or_init(open).clone())
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        self.snapshot.as_ref()?.place_of(target)
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        #[cfg(target_os = "macos")]
        self.clipboard.settle();
        Ok(())
    }
}

fn is_off(error: &DeviceError) -> bool {
    matches!(error, DeviceError::Failed { detail, .. } if detail.contains(OFF))
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&PNG_SIGNATURE)
}

fn scratch_file() -> PathBuf {
    let shot = SHOTS.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("usta-screenshot-{}-{shot}.png", process::id()))
}
