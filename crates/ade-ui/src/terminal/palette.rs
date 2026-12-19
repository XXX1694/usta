use ade_terminal::{Palette, Rgb};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, Rgba};

use crate::theme::ansi;

pub fn palette(cx: &App) -> Palette {
    let theme = cx.theme();
    let foreground = rgb(theme.foreground);
    let quiet = rgb(theme.muted_foreground);
    let mut colors = [foreground; 16];
    colors[0] = rgb(theme.secondary_active);
    colors[7] = between(foreground, quiet);
    colors[8] = quiet;
    for (index, (normal, bright)) in ansi::NORMAL.into_iter().zip(ansi::BRIGHT).enumerate() {
        colors[index + 1] = Rgb::hex(normal);
        colors[index + 9] = Rgb::hex(bright);
    }
    Palette {
        ansi: colors,
        foreground,
        background: rgb(theme.background),
        cursor: foreground,
    }
}

pub fn rgb(color: Hsla) -> Rgb {
    let color = Rgba::from(color);
    Rgb::new(channel(color.r), channel(color.g), channel(color.b))
}

pub fn hsla(color: Rgb) -> Hsla {
    Rgba {
        r: f32::from(color.r) / 255.,
        g: f32::from(color.g) / 255.,
        b: f32::from(color.b) / 255.,
        a: 1.,
    }
    .into()
}

fn channel(value: f32) -> u8 {
    (value.clamp(0., 1.) * 255.).round() as u8
}

fn between(first: Rgb, second: Rgb) -> Rgb {
    let mid = |a: u8, b: u8| u8::try_from((u16::from(a) + u16::from(b)) / 2).unwrap_or(u8::MAX);
    Rgb::new(
        mid(first.r, second.r),
        mid(first.g, second.g),
        mid(first.b, second.b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_survive_the_round_trip_through_the_theme_type() {
        for color in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(17, 17, 19),
            Rgb::new(91, 156, 245),
        ] {
            assert_eq!(rgb(hsla(color)), color);
        }
        assert_eq!(
            between(Rgb::new(0, 100, 255), Rgb::new(10, 200, 255)),
            Rgb::new(5, 150, 255)
        );
    }
}
