use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb as AnsiRgb};

use crate::readable::{Contrast, is_light, third_towards};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn hex(value: u32) -> Self {
        let [_, r, g, b] = value.to_be_bytes();
        Self { r, g, b }
    }

    pub fn dim(self) -> Self {
        Self {
            r: two_thirds(self.r),
            g: two_thirds(self.g),
            b: two_thirds(self.b),
        }
    }
}

fn two_thirds(channel: u8) -> u8 {
    u8::try_from(u16::from(channel) * 2 / 3).unwrap_or(channel)
}

impl From<AnsiRgb> for Rgb {
    fn from(color: AnsiRgb) -> Self {
        Self::new(color.r, color.g, color.b)
    }
}

impl From<Rgb> for AnsiRgb {
    fn from(color: Rgb) -> Self {
        AnsiRgb {
            r: color.r,
            g: color.g,
            b: color.b,
        }
    }
}

const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const FOREGROUND_INDEX: usize = 256;
const BACKGROUND_INDEX: usize = 257;
const CURSOR_INDEX: usize = 258;
const DIM_START: usize = 259;
const DIM_END: usize = 266;
const BRIGHT_FOREGROUND_INDEX: usize = 267;
const DIM_FOREGROUND_INDEX: usize = 268;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub ansi: [Rgb; 16],
    pub foreground: Rgb,
    pub background: Rgb,
    pub cursor: Rgb,
    pub least_contrast: Contrast,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            ansi: [
                Rgb::hex(0x1d1f21),
                Rgb::hex(0xcc6666),
                Rgb::hex(0xb5bd68),
                Rgb::hex(0xf0c674),
                Rgb::hex(0x81a2be),
                Rgb::hex(0xb294bb),
                Rgb::hex(0x8abeb7),
                Rgb::hex(0xc5c8c6),
                Rgb::hex(0x666666),
                Rgb::hex(0xd54e53),
                Rgb::hex(0xb9ca4a),
                Rgb::hex(0xe7c547),
                Rgb::hex(0x7aa6da),
                Rgb::hex(0xc397d8),
                Rgb::hex(0x70c0b1),
                Rgb::hex(0xeaeaea),
            ],
            foreground: Rgb::hex(0xc5c8c6),
            background: Rgb::hex(0x1d1f21),
            cursor: Rgb::hex(0xc5c8c6),
            least_contrast: Contrast::default(),
        }
    }
}

impl Palette {
    pub fn dimmed(&self, color: Rgb) -> Rgb {
        match is_light(self.background) {
            true => third_towards(color, self.background),
            false => color.dim(),
        }
    }

    pub fn indexed(&self, index: u8) -> Rgb {
        match index {
            0..=15 => self.ansi[usize::from(index)],
            16..=231 => {
                let cube = usize::from(index - 16);
                Rgb::new(
                    CUBE_LEVELS[cube / 36],
                    CUBE_LEVELS[cube / 6 % 6],
                    CUBE_LEVELS[cube % 6],
                )
            }
            232..=255 => {
                let level = 8 + 10 * (index - 232);
                Rgb::new(level, level, level)
            }
        }
    }

    pub fn by_index(&self, index: usize) -> Rgb {
        match index {
            0..=255 => self.indexed(u8::try_from(index).unwrap_or(u8::MAX)),
            BACKGROUND_INDEX => self.background,
            CURSOR_INDEX => self.cursor,
            DIM_START..=DIM_END => self.dimmed(self.ansi[index - DIM_START]),
            DIM_FOREGROUND_INDEX => self.dimmed(self.foreground),
            FOREGROUND_INDEX | BRIGHT_FOREGROUND_INDEX => self.foreground,
            _ => self.foreground,
        }
    }

    pub(crate) fn resolve(&self, color: Color, overrides: &Colors) -> Rgb {
        match color {
            Color::Spec(rgb) => rgb.into(),
            Color::Named(named) => self.overridden(named as usize, overrides),
            Color::Indexed(index) => self.overridden(usize::from(index), overrides),
        }
    }

    pub(crate) fn default_background(&self, overrides: &Colors) -> Rgb {
        self.overridden(NamedColor::Background as usize, overrides)
    }

    pub(crate) fn default_foreground(&self, overrides: &Colors) -> Rgb {
        self.overridden(NamedColor::Foreground as usize, overrides)
    }

    pub(crate) fn cursor_color(&self, overrides: &Colors) -> Rgb {
        self.overridden(NamedColor::Cursor as usize, overrides)
    }

    fn overridden(&self, index: usize, overrides: &Colors) -> Rgb {
        match overrides[index] {
            Some(color) => color.into(),
            None => self.by_index(index),
        }
    }
}
