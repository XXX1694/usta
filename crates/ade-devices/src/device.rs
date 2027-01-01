use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Area, Live};
use crate::setting::{Before, Setting};
use crate::sketch::{Sketch, Spot};
use crate::tree::Node;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Element(String),
    Point { x: i32, y: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Escape,
    Backspace,
    Back,
    Home,
}

impl Key {
    pub const ALL: [Key; 6] = [
        Key::Enter,
        Key::Tab,
        Key::Escape,
        Key::Backspace,
        Key::Back,
        Key::Home,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Key::Enter => "enter",
            Key::Tab => "tab",
            Key::Escape => "escape",
            Key::Backspace => "backspace",
            Key::Back => "back",
            Key::Home => "home",
        }
    }

    pub fn named(name: &str) -> Option<Key> {
        Key::ALL
            .into_iter()
            .find(|key| key.name().eq_ignore_ascii_case(name.trim()))
    }
}

pub trait Device: Send {
    fn platform(&self) -> &'static str;

    fn label(&self) -> String;

    fn lasting_name(&self) -> Option<String> {
        Some(self.label())
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError>;

    fn tree(&mut self) -> Result<Node, DeviceError>;

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError>;

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError>;

    fn key(&mut self, key: Key) -> Result<(), DeviceError>;

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError>;

    fn screenshot(&mut self) -> Result<Frame, DeviceError>;

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        self.screenshot().map(Some)
    }

    fn still(&mut self) -> Result<Frame, DeviceError> {
        self.screenshot()
    }

    fn is_only_shown(&self) -> bool {
        false
    }

    fn rest(&mut self) {}

    fn live(&self) -> Option<Live> {
        None
    }

    fn place_of(&self, _: &Target) -> Option<Area> {
        None
    }

    fn locate(&mut self, target: &Target) -> Option<Area> {
        self.place_of(target)
    }

    fn sketch(&mut self) -> Result<Sketch, DeviceError> {
        let tree = self.tree()?;
        let place = |node: &Node| self.place_of(&Target::Element(node.reference.clone()));
        Ok(Sketch::of(&tree, |node| place(node).map(Spot::from)))
    }

    fn mood(&mut self) -> String {
        String::new()
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        Err(DeviceError::Refused(
            "this device does not take touches from the preview".to_owned(),
        ))
    }

    fn set(&mut self, setting: &Setting, _app: &str) -> Result<Before, DeviceError> {
        Err(DeviceError::Unsupported(setting.name()))
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        Err(DeviceError::Unsupported(before.setting))
    }

    fn quit_app(&mut self, _app: &str) -> Result<(), DeviceError> {
        Ok(())
    }

    fn is_loading(&mut self) -> bool {
        false
    }

    fn problems(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn crashed(&mut self) -> bool {
        false
    }

    fn lent(&self) -> bool {
        false
    }

    fn why_lost(&self, error: &DeviceError) -> &'static str {
        error.plainly()
    }

    fn stop(&mut self) -> Result<(), DeviceError>;
}
