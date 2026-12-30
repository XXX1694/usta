use std::collections::HashMap;
use std::fs;

use super::QUICK;
use super::door::Door;
use super::link::Link;
use crate::live::{Bezel, Front, Shape};

const HARDWARE: &str = "hardware-qemu.ini";
const SKINS: &str = "skins";
const LAYOUT: &str = "layout";
const NATURAL_DENSITY: f32 = 160.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Avd {
    pub(super) model: String,
    pub(super) panel: Option<(i32, i32)>,
    pub(super) has_keyboard: bool,
    pub(super) shape: Option<Shape>,
}

impl Avd {
    pub(super) fn behind(door: &Door, link: &Link) -> Self {
        let hardware = fs::read_to_string(door.avd.join(HARDWARE)).unwrap_or_default();
        let facts = facts_in(&hardware);
        let kind = facts.get("hw.device.name").copied().unwrap_or_default();
        let is_a_name = !kind.is_empty() && !kind.contains(['/', '.']);
        let skin = door
            .launcher
            .parent()
            .filter(|_| is_a_name)
            .and_then(|sdk| fs::read_to_string(sdk.join(SKINS).join(kind).join(LAYOUT)).ok());
        let guest = link.shell(&["dumpsys", "display"], QUICK);
        let corner = guest.ok().and_then(|said| corner_in(&said));
        Self::described(&facts, kind, skin.as_deref(), corner)
    }

    fn described(
        facts: &HashMap<&str, &str>,
        kind: &str,
        skin: Option<&str>,
        corner: Option<f32>,
    ) -> Self {
        let number = |name: &str| {
            facts
                .get(name)
                .and_then(|number| number.parse::<i32>().ok())
                .filter(|number| *number > 0)
        };
        let panel = number("hw.lcd.width").zip(number("hw.lcd.height"));
        let density = number("hw.lcd.density").map_or(NATURAL_DENSITY, |density| density as f32);
        let mut frame = skin
            .and_then(|skin| Frame::in_layout(skin, panel?))
            .unwrap_or_default();
        frame.corner = corner.unwrap_or(frame.corner);
        Self {
            model: spoken(kind),
            panel,
            has_keyboard: facts.get("hw.keyboard").is_none_or(|has| is_yes(has)),
            shape: panel.map(|panel| shaped(panel, density, frame)),
        }
    }
}

pub(super) fn of_a_phone(panel: Option<(i32, i32)>, density: Option<f32>, display: &str) -> Avd {
    let frame = Frame {
        corner: corner_in(display).unwrap_or_default(),
        ..Frame::default()
    };
    let density = density.filter(|density| *density > 0.0);
    Avd {
        panel,
        shape: panel
            .zip(density)
            .map(|(panel, density)| shaped(panel, density, frame)),
        ..Avd::default()
    }
}

fn facts_in(text: &str) -> HashMap<&str, &str> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.trim(), value.trim()))
        .collect()
}

fn corner_in(display: &str) -> Option<f32> {
    let (_, corner) = display.split_once("RoundedCorner{")?;
    let (_, radius) = corner.split_once("radius=")?;
    let end = radius.find(|letter: char| !letter.is_ascii_digit())?;
    radius[..end].parse().ok()
}

fn is_yes(said: &str) -> bool {
    matches!(said, "yes" | "true" | "on" | "1")
}

fn spoken(kind: &str) -> String {
    let words = kind.split(['_', ' ']).filter(|word| !word.is_empty());
    let capital = |word: &str| {
        let mut letters = word.chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
    };
    words.map(capital).collect::<Vec<_>>().join(" ")
}

fn shaped(panel: (i32, i32), density: f32, frame: Frame) -> Shape {
    let points = |pixels: f32| pixels * NATURAL_DENSITY / density;
    let bezel = Bezel {
        left: points(frame.left),
        right: points(frame.right),
        top: points(frame.top),
        bottom: points(frame.bottom),
    };
    let corner = points(frame.corner);
    let outer_corner = if corner > 0.0 {
        corner + bezel.left.min(bezel.top)
    } else {
        0.0
    };
    Shape {
        screen: (points(panel.0 as f32), points(panel.1 as f32)),
        corner,
        front: Front::Plain,
        bezel,
        outer_corner,
        buttons: Vec::new(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Frame {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    corner: f32,
}

impl Frame {
    fn in_layout(layout: &str, panel: (i32, i32)) -> Option<Self> {
        let parts = Block::read(layout);
        let display = parts.at(&["parts", "device", "display"])?;
        let whole = parts.at(&["layouts", "portrait"])?;
        let screen = whole
            .blocks
            .iter()
            .map(|(_, block)| block)
            .find(|block| block.word("name") == Some("device"))?;
        let (width, height) = (panel.0 as f32, panel.1 as f32);
        if (display.number("width")?, display.number("height")?) != (width, height) {
            return None;
        }
        let (left, top) = (screen.number("x")?, screen.number("y")?);
        Some(Self {
            left,
            top,
            right: (whole.number("width")? - width - left).max(0.0),
            bottom: (whole.number("height")? - height - top).max(0.0),
            corner: display.number("corner_radius").unwrap_or_default(),
        })
    }
}

#[derive(Debug, Default)]
struct Block<'a> {
    words: Vec<(&'a str, &'a str)>,
    blocks: Vec<(&'a str, Block<'a>)>,
}

impl<'a> Block<'a> {
    fn read(text: &'a str) -> Self {
        let mut open = vec![("", Block::default())];
        for line in text.lines().map(str::trim) {
            if let Some(name) = line.strip_suffix('{') {
                open.push((name.trim(), Block::default()));
            } else if line == "}" {
                close_last(&mut open);
            } else if let Some((name, value)) = line.split_once(char::is_whitespace)
                && let Some((_, block)) = open.last_mut()
            {
                block.words.push((name, value.trim()));
            }
        }
        while open.len() > 1 {
            close_last(&mut open);
        }
        open.pop().map(|(_, block)| block).unwrap_or_default()
    }

    fn at(&self, path: &[&str]) -> Option<&Block<'a>> {
        path.iter().try_fold(self, |block, name| {
            block
                .blocks
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, block)| block)
        })
    }

    fn word(&self, name: &str) -> Option<&'a str> {
        self.words
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| *value)
    }

    fn number(&self, name: &str) -> Option<f32> {
        self.word(name)?.parse().ok()
    }
}

fn close_last<'a>(open: &mut Vec<(&'a str, Block<'a>)>) {
    if open.len() > 1
        && let Some(closed) = open.pop()
        && let Some((_, block)) = open.last_mut()
    {
        block.blocks.push(closed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HARDWARE: &str = "hw.lcd.width = 1280\nhw.lcd.height = 2856\nhw.lcd.density = 480\n\
        hw.keyboard = true\nhw.device.name = pixel_9_pro\n";
    const SKIN: &str = "parts {\n  device {\n    display {\n      width 1280\n      height 2856\n\
        x 0\n      y 0\n      corner_radius 109\n    }\n  }\n  portrait {\n    background {\n\
        image back.webp\n    }\n  }\n}\nlayouts {\n  portrait {\n    width 1408\n    height 2974\n\
        event EV_SW:0:1\n    part1 {\n      name portrait\n      x 0\n      y 0\n    }\n\
        part2 {\n      name device\n      x 60\n      y 61\n    }\n  }\n}\n";

    #[test]
    fn the_skin_of_an_avd_gives_the_body_in_points() {
        let avd = Avd::described(&facts_in(HARDWARE), "pixel_9_pro", Some(SKIN), None);
        assert_eq!(avd.model, "Pixel 9 Pro");
        assert_eq!(avd.panel, Some((1280, 2856)));
        assert!(avd.has_keyboard);
        let shape = avd
            .shape
            .unwrap_or_else(|| shaped((1, 1), 1.0, Frame::default()));
        assert_eq!(shape.screen, (1280.0 / 3.0, 952.0));
        assert_eq!((shape.bezel.left, shape.bezel.right), (20.0, 68.0 / 3.0));
        assert_eq!((shape.bezel.top, shape.bezel.bottom), (61.0 / 3.0, 19.0));
        assert_eq!(shape.corner, 109.0 / 3.0);
        assert_eq!(shape.outer_corner, 169.0 / 3.0);
    }

    #[test]
    fn the_corner_that_android_draws_wins_over_the_skin() {
        let said = "roundedCorners RoundedCorners{[RoundedCorner{position=TopLeft, radius=157, \
            center=Point(157, 157)}, RoundedCorner{position=TopRight, radius=157}]}";
        assert_eq!(corner_in(said), Some(157.0));
        assert_eq!(corner_in("roundedCorners null"), None);
        let facts = facts_in(HARDWARE);
        let avd = Avd::described(&facts, "pixel_9_pro", Some(SKIN), corner_in(said));
        assert!(avd.shape.is_some_and(|shape| shape.corner == 157.0 / 3.0));
    }

    #[test]
    fn an_avd_without_a_skin_keeps_its_true_size() {
        let facts =
            "hw.lcd.width = 1080\nhw.lcd.height = 2400\nhw.lcd.density = 420\nhw.keyboard = no\n";
        let avd = Avd::described(&facts_in(facts), "", None, None);
        assert_eq!((avd.model.as_str(), avd.has_keyboard), ("", false));
        let shape = avd
            .shape
            .unwrap_or_else(|| shaped((1, 1), 1.0, Frame::default()));
        assert_eq!((shape.corner, shape.bezel), (0.0, Bezel::default()));
        assert!((shape.screen.0 - 411.43).abs() < 0.01);
        assert_eq!(Avd::described(&HashMap::new(), "", None, None).shape, None);
        let other = Avd::described(&facts_in(facts), "pixel_9_pro", Some(SKIN), None);
        assert!(other.shape.is_some_and(|shape| shape.corner == 0.0));
    }
}
