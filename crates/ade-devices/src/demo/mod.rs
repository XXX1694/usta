mod canvas;
mod kind;
mod phone;
mod sketched;
mod world;

use std::sync::Arc;

pub use kind::DemoKind;
pub use phone::Beats;

use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Area, Live};
use crate::setting::{Before, Orientation, Setting, TextSize, Theme};
use crate::sketch::Sketch;
use crate::tree::{Bounds, Node};
use phone::Phone;
use world::Scene;

pub const DEMO_PHONE: &str = "ios:harbor-phone";
const PASSWORD: &str = "Password";
const SETTLE_UP: &str = "Settle up";
const POINTS: (i32, i32) = (402, 874);
const SIDEWAYS: &str = "sideways";
static SIGN_IN: &[u8] = include_bytes!("../../assets/harbor/sign-in.png");
static FACE_ID: &[u8] = include_bytes!("../../assets/harbor/face-id.png");
static TRIPS: &[u8] = include_bytes!("../../assets/harbor/trips.png");
static CURRENCY: &[u8] = include_bytes!("../../assets/harbor/currency.png");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    SignIn,
    FaceId,
    Trips,
    Currency,
}

impl Screen {
    const ALL: [Screen; 4] = [
        Screen::SignIn,
        Screen::FaceId,
        Screen::Trips,
        Screen::Currency,
    ];

    fn stepped(self, by: usize) -> Self {
        let at = Self::ALL.iter().position(|known| *known == self);
        Self::ALL[(at.unwrap_or(0) + by) % Self::ALL.len()]
    }

    fn next(self) -> Self {
        self.stepped(1)
    }

    fn previous(self) -> Self {
        self.stepped(Self::ALL.len() - 1)
    }

    fn picture(self) -> &'static [u8] {
        match self {
            Screen::SignIn => SIGN_IN,
            Screen::FaceId => FACE_ID,
            Screen::Trips => TRIPS,
            Screen::Currency => CURRENCY,
        }
    }

    fn elements(self) -> &'static [Element] {
        match self {
            Screen::SignIn => &[
                Element("heading", "Harbor", [24, 354, 110, 30]),
                Element("textbox", "Email", [24, 439, 354, 52]),
                Element("textbox", PASSWORD, [24, 503, 354, 52]),
                Element("button", "Forgot password?", [258, 568, 119, 18]),
                Element("button", "Sign in", [24, 603, 354, 52]),
                Element("button", "Use Face ID", [24, 667, 354, 52]),
                Element("button", "Create an account", [176, 808, 123, 20]),
            ],
            Screen::FaceId => &[
                Element("image", "Face ID", [149, 542, 104, 104]),
                Element("heading", "Unlock Harbor", [129, 671, 144, 20]),
                Element("text", "Look at your phone to sign in", [106, 702, 190, 38]),
                Element("button", "Use password instead", [24, 764, 354, 52]),
            ],
            Screen::Trips => &[
                Element("heading", "Trips", [20, 70, 80, 32]),
                Element("button", "Search", [342, 62, 40, 40]),
                Element("button", SETTLE_UP, [269, 146, 95, 38]),
                Element("cell", "Lisbon in October", [20, 284, 362, 191]),
                Element("cell", "Almaty mountains", [20, 489, 362, 191]),
                Element("button", "New expense", [176, 791, 50, 50]),
            ],
            Screen::Currency => &[
                Element("heading", "Currency", [21, 140, 93, 20]),
                Element("button", "Close", [352, 133, 30, 30]),
                Element("textbox", "Name or code", [20, 180, 362, 40]),
                Element("cell", "Kazakhstani tenge", [20, 265, 362, 64]),
                Element("cell", "Euro", [20, 374, 362, 64]),
                Element("cell", "British pound", [20, 438, 362, 64]),
            ],
        }
    }

    fn after(self, pressed: &str) -> Self {
        match (self, pressed) {
            (_, "Email" | PASSWORD | "Name or code" | "Currency" | "Trips") => self,
            (Screen::SignIn, "Sign in") => Screen::Trips,
            (Screen::FaceId, "Use password instead") => Screen::SignIn,
            (Screen::Currency, _) => Screen::Trips,
            _ => self.next(),
        }
    }
}

struct Element(&'static str, &'static str, [i32; 4]);

impl Element {
    fn bounds(&self) -> Bounds {
        let [x, y, width, height] = self.2;
        Bounds {
            x,
            y,
            width,
            height,
        }
    }

    fn contains(&self, x: i32, y: i32) -> bool {
        let Bounds {
            x: left,
            y: top,
            width,
            height,
        } = self.bounds();
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }
}

pub struct DemoPhone {
    kind: DemoKind,
    phone: Arc<Phone>,
    live: Live,
    beats: Beats,
}

impl DemoPhone {
    pub fn keeping_time_with(beats: &Beats) -> Self {
        Self::of(DemoKind::HARBOR, beats)
    }

    pub fn of(kind: DemoKind, beats: &Beats) -> Self {
        let (phone, live) = phone::switched_on(beats, kind.model);
        Self {
            kind,
            phone,
            live,
            beats: beats.clone(),
        }
    }

    fn screen(&self) -> Screen {
        self.phone.scene().screen
    }

    fn step(&self, by: usize) {
        self.phone.go(self.screen().stepped(by));
    }

    fn step_back(&self) {
        self.phone.go(self.screen().previous());
    }

    fn named(&self, reference: &str) -> Result<String, DeviceError> {
        self.page()
            .find(reference)
            .filter(|_| !reference.is_empty())
            .map(|element| element.name.clone())
            .ok_or_else(|| DeviceError::NoSuchElement(reference.to_owned()))
    }

    fn page(&self) -> Node {
        let lost = |element: &Element| self.phone.scene().look.short && element.1 == SETTLE_UP;
        let children = (1..)
            .zip(self.screen().elements())
            .filter(|(_, element)| !lost(element))
            .map(|(number, element)| Node {
                reference: format!("e{number}"),
                name: element.1.to_owned(),
                bounds: Some(element.bounds()),
                secret: element.1 == PASSWORD,
                ..Node::new(element.0)
            })
            .collect();
        Node {
            bounds: Some(Bounds {
                x: 0,
                y: 0,
                width: POINTS.0,
                height: POINTS.1,
            }),
            children,
            ..Node::new("screen")
        }
    }
}

impl Default for DemoPhone {
    fn default() -> Self {
        Self::keeping_time_with(&Beats::default())
    }
}

impl Device for DemoPhone {
    fn platform(&self) -> &'static str {
        self.kind.platform
    }

    fn label(&self) -> String {
        self.kind.label.to_owned()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        self.phone.go(Screen::SignIn);
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.beats.look();
        Ok(self.page())
    }

    fn sketch(&mut self) -> Result<Sketch, DeviceError> {
        Ok(sketched::sketch(&self.page(), self.phone.scene()))
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        let screen = self.screen();
        let pressed = match target {
            Target::Element(reference) => Some(self.named(reference)?),
            Target::Point { x, y } => screen
                .elements()
                .iter()
                .find(|element| element.contains(*x, *y))
                .map(|element| element.1.to_owned()),
        };
        self.beats.act();
        self.phone
            .go(pressed.map_or(screen.next(), |name| screen.after(&name)));
        Ok(())
    }

    fn type_text(&mut self, _: &str, into: Option<&str>) -> Result<(), DeviceError> {
        if let Some(reference) = into {
            self.named(reference)?;
        }
        self.beats.act();
        Ok(())
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.beats.act();
        match key {
            Key::Back | Key::Escape => self.step_back(),
            Key::Home => self.phone.go(Screen::SignIn),
            Key::Enter => self.step(1),
            Key::Tab | Key::Backspace => {}
        }
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        self.beats.act();
        if across.abs() <= down.abs() {
            self.phone.scroll_by(-down as f32 / POINTS.1 as f32);
        } else if across > 0 {
            self.step_back();
        } else {
            self.step(1);
        }
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        let scene = self.phone.scene();
        if scene == Scene::of(scene.screen) {
            return Ok(Frame::png(scene.screen.picture().to_vec()));
        }
        canvas::photograph(scene).map(Frame::png)
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        self.page().place_of(target)
    }

    fn mood(&mut self) -> String {
        format!("{:?}", self.phone.scene().look)
    }

    fn set(&mut self, setting: &Setting, _: &str) -> Result<Before, DeviceError> {
        let was = self.phone.scene();
        match setting {
            Setting::Theme(theme) => {
                self.phone
                    .look_like(|look| look.dark = *theme == Theme::Dark);
            }
            Setting::TextSize(size) => {
                let short = self.kind.loses_a_button_to_large_text
                    && matches!(size, TextSize::Large | TextSize::Huge);
                self.phone.look_like(|look| look.short = short);
            }
            Setting::Orientation(wanted) => {
                if was.is_turned() != (*wanted == Orientation::Landscape) {
                    self.phone.turn();
                }
            }
            Setting::Language(_) => {}
        }
        let sideways = if was.is_turned() { SIDEWAYS } else { "" };
        Ok(Before::new(setting.name(), "", sideways))
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        match before.setting {
            "theme" => self.phone.look_like(|look| look.dark = false),
            "text size" => self.phone.look_like(|look| look.short = false),
            "orientation" if self.phone.scene().is_turned() != (before.was() == SIDEWAYS) => {
                self.phone.turn();
            }
            _ => {}
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.live.close();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 16;

    fn size_of(picture: &[u8]) -> (u32, u32) {
        let number = |at: usize| {
            picture[at..at + 4]
                .iter()
                .fold(0, |number, byte| number << 8 | u32::from(*byte))
        };
        (number(SIDE), number(SIDE + 4))
    }

    #[test]
    fn the_screens_are_phone_pictures_and_stay_small() {
        let mut bytes = 0;
        for screen in Screen::ALL {
            assert_eq!(size_of(screen.picture()), (1206, 2622), "{screen:?}");
            bytes += screen.picture().len();
        }
        assert!(bytes < 1 << 20, "{bytes} bytes of pictures");
    }

    #[test]
    fn a_tap_goes_on_and_a_swipe_goes_back() -> Result<(), DeviceError> {
        let mut phone = DemoPhone::default();
        let first = phone.screenshot()?;
        for _ in Screen::ALL {
            let before = phone.screenshot()?;
            phone.tap(&Target::Point { x: 200, y: 690 })?;
            assert_ne!(phone.screenshot()?, before);
        }
        assert_eq!(phone.screenshot()?, first);
        phone.swipe((40, 400), (320, 410))?;
        assert_eq!(phone.screen(), Screen::Currency);
        assert!(phone.tree()?.count() > 3);
        let second = phone.place_of(&Target::Element("e2".to_owned()));
        assert!(second.is_some_and(|area| area.top > 0.1 && area.top < 0.2));
        phone.tap(&Target::Element("e2".to_owned()))?;
        phone.tap(&Target::Element("e2".to_owned()))?;
        assert_eq!(phone.screen(), Screen::Currency, "closed, then searched");
        assert!(phone.tap(&Target::Element("e90".to_owned())).is_err());
        Ok(())
    }
}
