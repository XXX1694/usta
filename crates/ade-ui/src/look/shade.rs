use gpui_kit::{Hsla, Rgba};

const STEP: f64 = 0.005;
const HALF_A_TURN: f64 = 180.0;
const WHOLE_TURN: f64 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shade {
    pub light: f64,
    pub chroma: f64,
    pub hue: f64,
}

fn linear(channel: f32) -> f64 {
    let channel = f64::from(channel);
    if channel <= 0.040_45 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn written(linear: f64) -> f32 {
    let channel = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    channel.clamp(0.0, 1.0) as f32
}

impl Shade {
    pub(crate) fn of(color: Hsla) -> Self {
        let color = Rgba::from(color);
        let [r, g, b] = [color.r, color.g, color.b].map(linear);
        let long = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let middle = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let short = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        let light = 0.2104542553 * long + 0.793617785 * middle - 0.0040720468 * short;
        let red = 1.9779984951 * long - 2.428592205 * middle + 0.4505937099 * short;
        let yellow = 0.0259040371 * long + 0.7827717662 * middle - 0.808675766 * short;
        Self {
            light,
            chroma: red.hypot(yellow),
            hue: yellow.atan2(red).to_degrees().rem_euclid(WHOLE_TURN),
        }
    }

    pub(crate) fn color(self) -> Hsla {
        let (yellow, red) = self.hue.to_radians().sin_cos();
        let (red, yellow) = (red * self.chroma, yellow * self.chroma);
        let long = self.light + 0.3963377774 * red + 0.2158037573 * yellow;
        let middle = self.light - 0.1055613458 * red - 0.0638541728 * yellow;
        let short = self.light - 0.0894841775 * red - 1.291485548 * yellow;
        let [long, middle, short] = [long, middle, short].map(|cone| cone.powi(3));
        let r = 4.0767416621 * long - 3.3077115913 * middle + 0.2309699292 * short;
        let g = -1.2684380046 * long + 2.6097574011 * middle - 0.3413193965 * short;
        let b = -0.0041960863 * long - 0.7034186147 * middle + 1.707614701 * short;
        Rgba {
            r: written(r),
            g: written(g),
            b: written(b),
            a: 1.0,
        }
        .into()
    }

    pub(crate) fn lighter(self, by: f64) -> Self {
        Self {
            light: (self.light + by).clamp(0.0, 1.0),
            ..self
        }
    }

    pub(crate) fn apart(self, other: Self) -> f64 {
        let turn = (self.hue - other.hue).abs();
        turn.min(WHOLE_TURN - turn).min(HALF_A_TURN)
    }
}

pub(crate) fn luminance(color: Rgba) -> f64 {
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

pub(crate) fn over(ink: Hsla, surface: Hsla) -> Hsla {
    let (ink, surface): (Rgba, Rgba) = (ink.into(), surface.into());
    let blend = |front: f32, back: f32| back + (front - back) * ink.a;
    Rgba {
        r: blend(ink.r, surface.r),
        g: blend(ink.g, surface.g),
        b: blend(ink.b, surface.b),
        a: 1.0,
    }
    .into()
}

pub(crate) fn ratio(ink: Hsla, surface: Hsla) -> f32 {
    let front = luminance(over(ink, surface).into());
    let back = luminance(surface.into());
    ((front.max(back) + 0.05) / (front.min(back) + 0.05)) as f32
}

pub(crate) fn reads_on(ink: Hsla, surfaces: &[Hsla], least: f32) -> bool {
    surfaces.iter().all(|surface| ratio(ink, *surface) >= least)
}

pub(crate) fn readable(ink: Hsla, surfaces: &[Hsla], least: f32) -> Option<Hsla> {
    moved_until(ink, |ink| reads_on(ink, surfaces, least))
}

pub(crate) fn moved_until(ink: Hsla, reads: impl Fn(Hsla) -> bool) -> Option<Hsla> {
    if reads(ink) {
        return Some(ink);
    }
    let shade = Shade::of(ink);
    let steps = (1..=(1.0 / STEP) as u32).map(|step| f64::from(step) * STEP);
    let moved = steps.flat_map(|by| [shade.lighter(by), shade.lighter(-by)]);
    moved.map(Shade::color).find(|color| reads(*color))
}

pub(crate) fn of_the_same_hue(ink: Hsla, reads: impl Fn(Hsla) -> bool) -> Option<Hsla> {
    let steps = (0..=(1.0 / STEP) as u32).map(|step| (f64::from(step) * STEP) as f32);
    let moved = steps.flat_map(|by| [ink.l + by, ink.l - by]);
    let shades = moved.map(|l| Hsla {
        l: l.clamp(0.0, 1.0),
        ..ink
    });
    shades.into_iter().find(|shade| reads(*shade))
}

#[cfg(test)]
fn lab(color: Hsla) -> [f64; 3] {
    let color = Rgba::from(color);
    let [r, g, b] = [color.r, color.g, color.b].map(linear);
    let white = [0.950_47, 1.0, 1.088_83];
    let seen = [
        0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b,
        0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b,
        0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b,
    ];
    let bent = |at: usize| {
        let share: f64 = seen[at] / white[at];
        match share > 0.008_856 {
            true => share.cbrt(),
            false => 7.787 * share + 16.0 / 116.0,
        }
    };
    let [x, y, z] = [bent(0), bent(1), bent(2)];
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

#[cfg(test)]
pub(crate) fn apart(one: Hsla, other: Hsla) -> f32 {
    let (one, other) = (lab(one), lab(other));
    let squares = (0..3).map(|at| (one[at] - other[at]).powi(2));
    squares.sum::<f64>().sqrt() as f32
}

pub(crate) fn tinted(ink: Hsla, share: f32, surface: Hsla) -> Hsla {
    over(Hsla { a: share, ..ink }, surface)
}

pub(crate) fn reads_in_a_pill(ink: Hsla, share: f32, surfaces: &[Hsla], least: f32) -> bool {
    let fills = surfaces.iter().map(|surface| tinted(ink, share, *surface));
    fills.into_iter().all(|fill| ratio(ink, fill) >= least)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{rgb, white};

    use super::*;

    fn near(one: Hsla, other: Hsla) -> bool {
        let (one, other) = (Rgba::from(one), Rgba::from(other));
        let parts = [one.r - other.r, one.g - other.g, one.b - other.b];
        parts.iter().all(|part| part.abs() < 0.005)
    }

    #[test]
    fn a_colour_comes_back_from_its_shade() {
        for color in [0x2ddcc8, 0x050505, 0xffffff, 0xbb0f0b, 0x8cbafe, 0x808080] {
            let color = Hsla::from(rgb(color));
            assert!(near(Shade::of(color).color(), color), "{color:?}");
        }
        assert!((Shade::of(white()).light - 1.0).abs() < 0.001);
    }

    #[test]
    fn an_ink_is_moved_only_as_far_as_it_has_to_and_keeps_its_hue() {
        let (dark, light) = (Hsla::from(rgb(0x050505)), Hsla::from(rgb(0xfafafa)));
        let blue = Hsla::from(rgb(0x3355ff));
        for ground in [dark, light] {
            let moved = readable(blue, &[ground], 4.5).unwrap();
            assert!((4.5..5.2).contains(&ratio(moved, ground)) || moved == blue);
            assert!(Shade::of(moved).apart(Shade::of(blue)) < 8.0, "{moved:?}");
        }
        assert_eq!(readable(white(), &[dark], 4.5), Some(white()));
        let both = [dark, light];
        assert_eq!(readable(blue, &both, 7.0), None, "nothing reads on both");
    }
}
