use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use ade_core::Program;

use crate::by_hand::ByHand;
use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Area, Live};
use crate::setting::{Before, Setting, turn_back, turn_to};
use crate::steady::Steady;
use crate::tree::{Bounds, Node};

use super::camera::Camera;
#[cfg(target_os = "macos")]
use super::clipboard::Clipboard;
use super::eyes::{Eyes, Spot};
use super::glimpse::Glimpse;
use super::hollow::look_into;
#[cfg(target_os = "macos")]
use super::live;
use super::memory::Memory;
use super::panel::{Panel, in_plain_words, parse_panel, upright};
use super::tidy::tidy;
use super::ui::tree_of;
use super::web_page::read_the_web_page;
use super::{AXE_HINT, QUICK, SLOW, Simctl, input, settings};

const PRESSED: Duration = Duration::from_millis(40);
const OFF: &str = "is not booted";
const SAFARI_SPEAKS: &str =
    "a page in Safari takes the simulator's own language, only an app can be started in another";

pub struct IosDevice {
    simctl: Program,
    axe: Option<Program>,
    #[cfg(target_os = "macos")]
    tools: Simctl,
    #[cfg(target_os = "macos")]
    clipboard: Clipboard,
    live: OnceLock<Live>,
    udid: String,
    snapshot: Option<Node>,
    camera: Camera,
    steady: Steady,
    speaks: Option<String>,
    eyes: Eyes,
    web: Memory,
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
            eyes: Eyes::of(tools.axe.clone(), &udid, tools.keeps_axe),
            web: Memory::default(),
            simctl: tools.simctl.clone(),
            camera: Camera::of(tools.simctl.clone(), &udid),
            axe: tools.axe.clone(),
            #[cfg(target_os = "macos")]
            clipboard: tools.clipboard_of(&udid),
            live: OnceLock::new(),
            #[cfg(target_os = "macos")]
            tools,
            udid,
            snapshot: None,
            steady: Steady::default(),
            speaks: None,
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
        Ok(self.axe_program()?.text(&args, patience)?)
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

    fn panel(&self) -> Result<Panel, DeviceError> {
        let words = ["--output", "json", "displays", "--udid", self.udid.as_str()];
        let said = self.axe_program()?.text(&words, QUICK);
        parse_panel(&said.map_err(|error| in_plain_words(error.into()))?)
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
        self.axe_program()?.fed(&words, text, SLOW)?;
        Ok(())
    }

    fn pasted(&self, text: &str) -> Result<(), DeviceError> {
        let press = || self.axe(&input::PASTE, QUICK).map(drop);
        #[cfg(target_os = "macos")]
        return self.clipboard.paste(text, press);
        #[cfg(not(target_os = "macos"))]
        {
            self.simctl.fed(&["pbcopy", &self.udid], text, QUICK)?;
            press()
        }
    }

    fn is_missing(&self, bundle: &str) -> bool {
        self.simctl
            .text(&["get_app_container", &self.udid, bundle], QUICK)
            .is_err_and(|error| input::has_no_container(&error.into()))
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
        let opened = match self.speaks.as_deref().filter(|_| verb == input::LAUNCH) {
            Some(language) => {
                let words = input::launching_in(language);
                let [again, languages, spoken, locale, place] = &words;
                let asked = [
                    verb, again, &self.udid, target, languages, spoken, locale, place,
                ];
                self.simctl.text(&asked, SLOW)
            }
            None => self.simctl.text(&[verb, &self.udid, target], SLOW),
        };
        let Err(error) = opened else {
            return Ok(());
        };
        if verb == input::LAUNCH && self.is_missing(target) {
            return Err(DeviceError::Refused(format!(
                "no app with the bundle identifier {target} is installed on this simulator"
            )));
        }
        Err(input::unopened(target, error.into()))
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let mut page = self.eyes.page()?;
        let ask = |spots: &[Spot]| self.eyes.at(spots);
        look_into(&mut page, ask);
        let glimpse = |screen| Glimpse::of_the(self.live.get()?, screen);
        read_the_web_page(&mut page, &mut self.web, glimpse, ask);
        let tree = self.steady.named(tree_of(&page)?);
        self.snapshot = Some(tree.clone());
        Ok(tidy(tree.compact()))
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        match self.panel() {
            Ok(panel) => return Ok(panel.size),
            Err(error) if is_off(&error) => return Err(error),
            Err(error) => tracing::debug!(%error, "axe did not name the active screen"),
        }
        let tree = tree_of(&self.eyes.page()?)?;
        tree.extent()
            .ok_or_else(|| DeviceError::Parse("describe-ui gave the screen no size".to_owned()))
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.axe_program()?;
        let (x, y) = self.point_of(target)?;
        if self.hand().taps(self.place_of(target))? {
            return Ok(());
        }
        self.axe(&["tap", "-x", &x.to_string(), "-y", &y.to_string()], QUICK)
            .map(drop)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.axe_program()?;
        if let Some(reference) = into {
            let field = Target::Element(reference.to_owned());
            self.point_of(&field)?;
            if !self.hand().taps_a_field(self.place_of(&field))? {
                self.tap(&field)?;
            }
        }
        if text.is_empty() || self.hand().types(text)? {
            return Ok(());
        }
        let typed = match self.keyed(text) {
            Err(error) if input::has_no_key(&error) => self.pasted(text),
            typed => typed,
        };
        typed.map_err(|error| error.without(text))
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        if key == Key::Back && self.hand().goes_back()? {
            return Ok(());
        }
        let words = input::keystroke(key)?;
        if self.hand().presses(key)? {
            return Ok(());
        }
        self.axe(&words, QUICK).map(drop)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        let place = |(x, y): (i32, i32)| self.place_of(&Target::Point { x, y });
        if self.hand().swipes(place(from), place(to))? {
            return Ok(());
        }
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
        let taken = self.camera.taken()?;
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

    fn mood(&mut self) -> String {
        let speaks = self.speaks.as_deref().unwrap_or_default();
        format!("{} {speaks}", settings::mood(&self.simctl, &self.udid))
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, DeviceError> {
        match setting {
            Setting::Language(language) => {
                if input::opening(app)? != input::LAUNCH {
                    return Err(DeviceError::Refused(SAFARI_SPEAKS.to_owned()));
                }
                let was = self.speaks.replace(language.clone()).unwrap_or_default();
                Ok(Before::new(setting.name(), app, was))
            }
            Setting::Orientation(wanted) => match self.live() {
                Some(live) => turn_to(&live, *wanted),
                None => Err(DeviceError::Unsupported(setting.name())),
            },
            other => settings::set(&self.simctl, &self.udid, other),
        }
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        match before.setting {
            "language" => {
                self.speaks = Some(before.was().to_owned()).filter(|was| !was.is_empty());
                self.quit_app(&before.app)
            }
            "orientation" => {
                let live = self
                    .live()
                    .ok_or(DeviceError::Unsupported(before.setting))?;
                turn_back(&live, before)
            }
            _ => settings::put_back(&self.simctl, &self.udid, before),
        }
    }

    fn quit_app(&mut self, app: &str) -> Result<(), DeviceError> {
        if input::opening(app).is_ok_and(|verb| verb == input::LAUNCH) {
            let ended = self.simctl.text(&["terminate", &self.udid, app], QUICK);
            if let Err(error) = ended {
                tracing::debug!(%error, "the app was not running");
            }
        }
        Ok(())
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
