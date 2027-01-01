use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use crate::by_hand::ByHand;
use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Area, Live, Place, Turn};
use crate::setting::{Before, Setting, turn_back, turn_to};
use crate::steady::Steady;
use crate::tree::{Bounds, Node};

use super::browser::{PageWatch, wake};
use super::dump::{hierarchy_in, laid_in, parse_dump};
use super::fence::Fence;
use super::link::Link;
use super::mirror::Seen;
use super::reader::Reader;
use super::{QUICK, SLOW, input, live, phone, settings};

const PRESSED: Duration = Duration::from_millis(12);
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
const PNG_WIDTH_AT: usize = 16;
const PNG_HEIGHT_AT: usize = 20;
const SWIPE_MILLISECONDS: u32 = 300;

pub struct AndroidDevice {
    link: Link,
    snapshot: Option<Node>,
    laid: Turn,
    size: Option<(i32, i32)>,
    live: OnceLock<Live>,
    avd: OnceLock<String>,
    pages: PageWatch,
    steady: Steady,
    reader: Reader,
    fence: Option<Fence>,
    seen: Seen,
}

impl fmt::Debug for AndroidDevice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AndroidDevice")
            .field("link", &self.link)
            .finish_non_exhaustive()
    }
}

impl AndroidDevice {
    pub(super) fn over(link: Link) -> Self {
        Self {
            reader: Reader::wanted(link.reads_fast),
            pages: PageWatch::beside(link.reads_fast),
            fence: link.is_a_phone().then(Fence::default),
            link,
            snapshot: None,
            laid: Turn::Upright,
            size: None,
            live: OnceLock::new(),
            avd: OnceLock::new(),
            steady: Steady::default(),
            seen: Seen::default(),
        }
    }

    #[must_use]
    pub(super) fn in_a_hand(self, seen: Seen) -> Self {
        Self {
            fence: None,
            seen,
            ..self
        }
    }

    fn stays_in_the_app(&self) -> Result<(), DeviceError> {
        match &self.fence {
            Some(fence) => fence.has_the_app_in_front(&self.link),
            None => Ok(()),
        }
    }

    fn keeps_its_settings(&self) -> Result<(), DeviceError> {
        match self.link.is_a_phone() {
            true => Err(DeviceError::Refused(phone::NO_SETTINGS.to_owned())),
            false => Ok(()),
        }
    }

    fn dumped(&mut self) -> Result<String, DeviceError> {
        if let Some(page) = self.reader.page(&self.link)? {
            return Ok(page);
        }
        let words = ["exec-out", "uiautomator", "dump", "/dev/tty"];
        let printed = self.link.text(&words, SLOW)?;
        hierarchy_in(&printed).map(str::to_owned)
    }

    fn taps_with_a_finger(&self, (x, y): (i32, i32)) -> Result<(), DeviceError> {
        self.link.input(&["tap", &x.to_string(), &y.to_string()])
    }

    fn is_in_a_hand(&self) -> bool {
        self.live.get().is_some_and(|live| live.hold().is_held())
    }

    fn held(&self) -> Turn {
        let pictures = self.live.get().map(Live::pictures);
        pictures
            .and_then(|pictures| pictures.borrow().as_ref().map(|picture| picture.held))
            .unwrap_or(self.laid)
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
        let here = match self.link.is_a_phone() {
            true => "phone",
            false => "emulator",
        };
        Err(DeviceError::Refused(format!(
            "no app with the package {package} is installed on this {here}"
        )))
    }

    fn hand(&self) -> ByHand<'_> {
        ByHand {
            live: self.live.get(),
            pressed: PRESSED,
        }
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

    fn lasting_name(&self) -> Option<String> {
        if self.avd.get().is_none() {
            let _ = self.avd.set(self.link.avd_name()?);
        }
        self.avd.get().cloned()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        let words = input::opening(target)?;
        if let Some(package) = input::package_in(target) {
            self.needs_installed(package)?;
        }
        if let Some(fence) = &mut self.fence {
            let package = fence.may_open(&self.link, target)?;
            fence.is_around(package);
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
        self.stays_in_the_app()?;
        let mut hierarchy = self.dumped()?;
        if !self.is_in_a_hand()
            && let Some(browser) = self.pages.lost_in(&hierarchy)
        {
            tracing::debug!(
                browser,
                "the page is gone from the tree, leaving it for a moment"
            );
            wake(&self.link, browser)?;
            hierarchy = self.dumped()?;
        }
        let tree = self.steady.named(parse_dump(&hierarchy)?);
        self.laid = laid_in(&hierarchy);
        self.snapshot = Some(tree.clone());
        Ok(tree.compact())
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.stays_in_the_app()?;
        let point = self.point_of(target)?;
        self.taps_with_a_finger(point)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.stays_in_the_app()?;
        if let Some(reference) = into {
            let field = Target::Element(reference.to_owned());
            let point = self.point_of(&field)?;
            if !self.hand().can_type() {
                input::typed(text)?;
            }
            let tap = || self.taps_with_a_finger(point);
            match self.live.get() {
                Some(live) => live.until_a_field_takes(tap)?,
                None => tap()?,
            }
        }
        if !text.is_ascii() && self.hand().types(text)? {
            return Ok(());
        }
        self.link.type_in(text)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        if key != Key::Home {
            self.stays_in_the_app()?;
        }
        self.link.input(&["keyevent", input::keycode(key)])
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.stays_in_the_app()?;
        let ends = [from.0, from.1, to.0, to.1];
        if self.reader.swipes(&self.link, ends, SWIPE_MILLISECONDS)? {
            return Ok(());
        }
        let [x1, y1, x2, y2] = ends.map(|number| number.to_string());
        let takes = SWIPE_MILLISECONDS.to_string();
        self.link.input(&["swipe", &x1, &y1, &x2, &y2, &takes])
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        let seen = self.seen.size();
        if seen.or(self.size).is_none() {
            self.screenshot()?;
        }
        seen.or(self.size)
            .ok_or_else(|| DeviceError::Parse("screencap gave the screen no size".to_owned()))
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.stays_in_the_app()?;
        let bytes = self.link.bytes(&["exec-out", "screencap", "-p"], SLOW)?;
        if !bytes.starts_with(&PNG_SIGNATURE) {
            return Err(DeviceError::Parse(
                "screencap did not print a PNG image".to_owned(),
            ));
        }
        self.size = png_size(&bytes);
        Ok(Frame::png(bytes))
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        let on_the_page = self.snapshot.as_ref()?.place_of(target)?;
        Some(shown(on_the_page, self.laid, self.held()))
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.get_or_init(|| live::over(&self.link)).clone())
    }

    fn mood(&mut self) -> String {
        settings::mood(&self.link)
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, DeviceError> {
        self.keeps_its_settings()?;
        match setting {
            Setting::Orientation(wanted) => match self.live() {
                Some(live) => turn_to(&live, *wanted),
                None => Err(DeviceError::Unsupported(setting.name())),
            },
            other => settings::set(&self.link, other, app),
        }
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        self.keeps_its_settings()?;
        if before.setting != "orientation" {
            return settings::put_back(&self.link, before);
        }
        let live = self
            .live()
            .ok_or(DeviceError::Unsupported(before.setting))?;
        turn_back(&live, before)
    }

    fn quit_app(&mut self, app: &str) -> Result<(), DeviceError> {
        let is_ours = |package: &&str| self.fence.as_ref().is_none_or(|fence| fence.holds(package));
        match input::package_of(app).filter(is_ours) {
            Some(package) => {
                let words = ["am", "force-stop", package];
                self.link.shell(&words, QUICK).map(drop)
            }
            None => Ok(()),
        }
    }

    fn why_lost(&self, error: &DeviceError) -> &'static str {
        match (self.link.is_a_phone(), error) {
            (true, DeviceError::Failed { detail, .. }) => phone::why_lost(detail),
            (true, DeviceError::TimedOut(_)) => phone::OFFLINE,
            _ => error.plainly(),
        }
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        Ok(())
    }
}

fn shown(on_the_page: Area, laid: Turn, held: Turn) -> Area {
    if laid == held {
        return on_the_page;
    }
    let corner = |at: Place| held.shown(laid.native(at));
    let from = corner(Place::new(on_the_page.left, on_the_page.top));
    let to = corner(Place::new(
        on_the_page.left + on_the_page.width,
        on_the_page.top + on_the_page.height,
    ));
    Area {
        left: from.x.min(to.x),
        top: from.y.min(to.y),
        width: (from.x - to.x).abs(),
        height: (from.y - to.y).abs(),
    }
}

fn png_size(bytes: &[u8]) -> Option<(i32, i32)> {
    let side = |at: usize| {
        let field = bytes.get(at..at + 4)?.try_into().ok()?;
        i32::try_from(u32::from_be_bytes(field))
            .ok()
            .filter(|side| *side > 0)
    };
    Some((side(PNG_WIDTH_AT)?, side(PNG_HEIGHT_AT)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_that_did_not_turn_with_the_phone_lies_on_its_side() {
        let button = Area {
            left: 0.0,
            top: 0.25,
            width: 0.5,
            height: 0.125,
        };
        let turned = Turn::ThreeQuarters;
        assert_eq!(shown(button, turned, turned), button);
        let lying = shown(button, Turn::Upright, turned);
        assert_eq!(
            lying,
            Area {
                left: 0.25,
                top: 0.5,
                width: 0.125,
                height: 0.5
            }
        );
        assert_eq!(shown(lying, turned, Turn::Upright), button);
    }
}
