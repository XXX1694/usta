use ade_terminal::{Contrast, Palette, Rgb};
use gpui_kit::{App, Hsla, Rgba};

use crate::look::ActiveLook as _;

pub fn palette(cx: &App) -> Palette {
    let look = &cx.look().terminal;
    let mut colors = [rgb(look.bright_white); 16];
    colors[0] = rgb(look.black);
    colors[7] = rgb(look.white);
    colors[8] = rgb(look.bright_black);
    for (index, (normal, bright)) in look.normal.into_iter().zip(look.bright).enumerate() {
        colors[index + 1] = rgb(normal);
        colors[index + 9] = rgb(bright);
    }
    Palette {
        ansi: colors,
        foreground: rgb(look.text),
        background: rgb(look.ground),
        cursor: rgb(look.cursor),
        least_contrast: Contrast::of(look.least_contrast),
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
    }
}
