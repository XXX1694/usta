use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::tree::{Bounds, Node};

pub const DEMO_PHONE: &str = "ios:harbor-phone";
const LABEL: &str = "Harbor phone";
const POINTS: (i32, i32) = (402, 874);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
            Screen::SignIn => include_bytes!("../assets/harbor/sign-in.png"),
            Screen::FaceId => include_bytes!("../assets/harbor/face-id.png"),
            Screen::Trips => include_bytes!("../assets/harbor/trips.png"),
            Screen::Currency => include_bytes!("../assets/harbor/currency.png"),
        }
    }

    fn elements(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Screen::SignIn => &[
                ("heading", "Harbor"),
                ("textfield", "Email"),
                ("textfield", "Password"),
                ("button", "Sign in"),
                ("button", "Use Face ID"),
                ("button", "Create an account"),
            ],
            Screen::FaceId => &[
                ("heading", "Unlock Harbor"),
                ("text", "Look at your phone to sign in"),
                ("button", "Use password instead"),
            ],
            Screen::Trips => &[
                ("heading", "Trips"),
                ("button", "Search"),
                ("button", "Settle up"),
                ("cell", "Lisbon in October"),
                ("cell", "Almaty mountains"),
                ("button", "New expense"),
            ],
            Screen::Currency => &[
                ("heading", "Currency"),
                ("searchfield", "Name or code"),
                ("cell", "Kazakhstani tenge"),
                ("cell", "Euro"),
                ("cell", "British pound"),
            ],
        }
    }
}

#[derive(Debug, Default)]
pub struct DemoPhone {
    screen: Screen,
    shown: Option<Screen>,
}

impl DemoPhone {
    fn go(&mut self, screen: Screen) {
        self.screen = screen;
    }
}

impl Device for DemoPhone {
    fn platform(&self) -> &'static str {
        "ios"
    }

    fn label(&self) -> String {
        LABEL.to_owned()
    }

    fn open(&mut self, _: &str) -> Result<(), DeviceError> {
        self.go(Screen::SignIn);
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        let height = POINTS.1 / 8;
        let children = (0..)
            .zip(self.screen.elements())
            .map(|(row, (role, name))| Node {
                reference: format!("e{}", row + 1),
                name: (*name).to_owned(),
                bounds: Some(Bounds {
                    x: 0,
                    y: row * height,
                    width: POINTS.0,
                    height,
                }),
                ..Node::new(*role)
            })
            .collect();
        Ok(Node {
            children,
            ..Node::new("screen")
        })
    }

    fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
        self.go(self.screen.next());
        Ok(())
    }

    fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
        Ok(())
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        match key {
            Key::Back | Key::Escape => self.go(self.screen.previous()),
            Key::Home => self.go(Screen::SignIn),
            Key::Enter => self.go(self.screen.next()),
            Key::Tab | Key::Backspace => {}
        }
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        if across.abs() > down.abs() {
            self.go(if across > 0 {
                self.screen.previous()
            } else {
                self.screen.next()
            });
        }
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        Ok(Frame::png(self.screen.picture().to_vec()))
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        if self.shown == Some(self.screen) {
            return Ok(None);
        }
        self.shown = Some(self.screen);
        self.screenshot().map(Some)
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        Ok(POINTS)
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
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
    fn a_tap_goes_on_and_a_screen_is_sent_once() -> Result<(), DeviceError> {
        let mut phone = DemoPhone::default();
        let first = phone.frame()?;
        assert!(first.is_some());
        assert_eq!(phone.frame()?, None);
        for _ in Screen::ALL {
            let before = phone.screenshot()?;
            phone.tap(&Target::Point { x: 200, y: 690 })?;
            assert_ne!(phone.frame()?, Some(before));
        }
        assert_eq!(Some(phone.screenshot()?), first);
        phone.swipe((40, 400), (320, 410))?;
        assert_eq!(phone.screen, Screen::Currency);
        assert!(phone.tree()?.count() > 3);
        Ok(())
    }
}
