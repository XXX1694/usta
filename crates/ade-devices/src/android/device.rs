use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::tree::{Bounds, Node};

use super::dump::{hierarchy_in, parse_dump};
use super::link::Link;
use super::{QUICK, SLOW, input};

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
const SWIPE_MILLISECONDS: &str = "300";

#[derive(Debug)]
pub struct AndroidDevice {
    link: Link,
    snapshot: Option<Node>,
}

impl AndroidDevice {
    pub(super) fn over(link: Link) -> Self {
        Self {
            link,
            snapshot: None,
        }
    }

    fn input(&self, words: &[&str]) -> Result<(), DeviceError> {
        let args: Vec<&str> = ["input"].into_iter().chain(words.iter().copied()).collect();
        self.link.shell(&args, QUICK).map(drop)
    }

    fn needs_installed(&self, package: &str) -> Result<(), DeviceError> {
        let installed = match self.link.shell(&["pm", "path", package], QUICK) {
            Ok(said) => said.contains("package:"),
            Err(silent) if silent.failed_silently() => false,
            Err(other) => return Err(other),
        };
        if installed {
            return Ok(());
        }
        Err(DeviceError::Refused(format!(
            "no app with the package {package} is installed on this emulator"
        )))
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
}

impl Device for AndroidDevice {
    fn platform(&self) -> &'static str {
        "android"
    }

    fn label(&self) -> String {
        self.link.serial().to_owned()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        let words = input::opening(target)?;
        if let Some(package) = input::package_in(target) {
            self.needs_installed(package)?;
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let said = self.link.shell(&words, SLOW)?;
        match input::complaint(&said) {
            Some(detail) => Err(DeviceError::Failed {
                program: input::spoken(&words),
                detail,
            }),
            None => Ok(()),
        }
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let printed = self
            .link
            .text(&["exec-out", "uiautomator", "dump", "/dev/tty"], SLOW)?;
        let tree = parse_dump(hierarchy_in(&printed)?)?;
        self.snapshot = Some(tree.clone());
        Ok(tree.compact())
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        let (x, y) = self.point_of(target)?;
        self.input(&["tap", &x.to_string(), &y.to_string()])
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        let pieces = input::typed(text)?;
        if let Some(reference) = into {
            self.tap(&Target::Element(reference.to_owned()))?;
        }
        pieces
            .iter()
            .try_for_each(|piece| self.input(&["text", piece]))
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.input(&["keyevent", input::keycode(key)])
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        let ends = [from.0, from.1, to.0, to.1].map(|number| number.to_string());
        let [x1, y1, x2, y2] = &ends;
        self.input(&["swipe", x1, y1, x2, y2, SWIPE_MILLISECONDS])
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        let bytes = self.link.bytes(&["exec-out", "screencap", "-p"], SLOW)?;
        if !bytes.starts_with(&PNG_SIGNATURE) {
            return Err(DeviceError::Parse(
                "screencap did not print a PNG image".to_owned(),
            ));
        }
        Ok(Frame::png(bytes))
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}
