use std::cell::Cell;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use ade_core::Density;
use gpui_kit::{AbsoluteLength, DefiniteLength, Length, Pixels, px};

const HALF_A_POINT: f32 = 2.0;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static DENSITY: Cell<Density> = const { Cell::new(Density::Usual) };
}

pub fn scale() -> f32 {
    SCALE.get()
}

pub fn set_scale(scale: f32) {
    SCALE.set(scale);
}

pub fn density() -> Density {
    DENSITY.get()
}

pub fn set_density(density: Density) {
    DENSITY.set(density);
}

pub fn by_density([tight, usual, roomy]: [Pixels; 3]) -> Pixels {
    match density() {
        Density::Tight => tight,
        Density::Usual => usual,
        Density::Roomy => roomy,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Size {
    usual: f32,
    closer: f32,
    wider: f32,
}

pub const fn at(points: f32) -> Size {
    Size {
        usual: points,
        closer: 0.0,
        wider: 0.0,
    }
}

impl Size {
    pub const fn breathes(self, tight: f32, roomy: f32) -> Size {
        Size {
            usual: self.usual,
            closer: self.usual - tight,
            wider: roomy - self.usual,
        }
    }

    fn own(self) -> f32 {
        match density() {
            Density::Tight => self.usual - self.closer,
            Density::Usual => self.usual,
            Density::Roomy => self.usual + self.wider,
        }
    }

    fn each(self, change: impl Fn(f32) -> f32) -> Size {
        Size {
            usual: change(self.usual),
            closer: change(self.closer),
            wider: change(self.wider),
        }
    }

    fn with(self, other: Size, join: impl Fn(f32, f32) -> f32) -> Size {
        Size {
            usual: join(self.usual, other.usual),
            closer: join(self.closer, other.closer),
            wider: join(self.wider, other.wider),
        }
    }

    pub fn px(self) -> Pixels {
        px(self.points())
    }

    pub fn lines(self, count: f32) -> Pixels {
        self.px().round() * count
    }

    fn no_more_than_asked(self) -> f32 {
        let scale = scale();
        match scale == 1.0 {
            true => self.own(),
            false => (self.own() * scale * HALF_A_POINT).floor() / HALF_A_POINT,
        }
    }

    pub fn points(self) -> f32 {
        let scale = scale();
        match scale == 1.0 {
            true => self.own(),
            false => (self.own() * scale * HALF_A_POINT).round() / HALF_A_POINT,
        }
    }
}

macro_rules! becomes {
    ($($length:ty),*) => {
        $(impl From<Size> for $length {
            fn from(size: Size) -> Self {
                size.px().into()
            }
        })*
    };
}

becomes!(DefiniteLength, Length);

impl From<Size> for AbsoluteLength {
    fn from(letters: Size) -> Self {
        px(letters.no_more_than_asked()).into()
    }
}

impl From<Size> for Pixels {
    fn from(size: Size) -> Self {
        size.px()
    }
}

impl From<Size> for f32 {
    fn from(size: Size) -> Self {
        size.points()
    }
}

impl Mul<f32> for Size {
    type Output = Size;

    fn mul(self, times: f32) -> Size {
        self.each(|points| points * times)
    }
}

impl Div<f32> for Size {
    type Output = Size;

    fn div(self, parts: f32) -> Size {
        self.each(|points| points / parts)
    }
}

impl Neg for Size {
    type Output = Size;

    fn neg(self) -> Size {
        self.each(|points| -points)
    }
}

impl Add for Size {
    type Output = Size;

    fn add(self, other: Size) -> Size {
        self.with(other, |own, more| own + more)
    }
}

impl Sub for Size {
    type Output = Size;

    fn sub(self, other: Size) -> Size {
        self.with(other, |own, less| own - less)
    }
}

impl Add<Pixels> for Size {
    type Output = Pixels;

    fn add(self, other: Pixels) -> Pixels {
        self.px() + other
    }
}

impl Sub<Pixels> for Size {
    type Output = Pixels;

    fn sub(self, other: Pixels) -> Pixels {
        self.px() - other
    }
}

impl Add<Size> for Pixels {
    type Output = Pixels;

    fn add(self, other: Size) -> Pixels {
        self + other.px()
    }
}

impl Sub<Size> for Pixels {
    type Output = Pixels;

    fn sub(self, other: Size) -> Pixels {
        self - other.px()
    }
}

impl Div<Size> for Pixels {
    type Output = f32;

    fn div(self, line: Size) -> f32 {
        self / line.px()
    }
}

impl AddAssign<Size> for Pixels {
    fn add_assign(&mut self, other: Size) {
        *self += other.px();
    }
}

impl SubAssign<Size> for Pixels {
    fn sub_assign(&mut self, other: Size) {
        *self -= other.px();
    }
}

impl PartialEq<Size> for Pixels {
    fn eq(&self, other: &Size) -> bool {
        *self == other.px()
    }
}

impl PartialOrd<Size> for Pixels {
    fn partial_cmp(&self, other: &Size) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&other.px())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_itself_until_the_text_grows() {
        let row = at(32.);
        assert_eq!((row.px(), row.points()), (px(32.), 32.));
        assert_eq!(px(100.) - row * 2., px(36.));
        assert!(px(33.) > row && px(32.) == row);
        assert_eq!(px(96.) / row, 3.);
        set_scale(1.1);
        assert_eq!(row.px(), px(35.));
        assert_eq!(at(26.).px(), px(28.5));
        assert_eq!(px(100.) - row, px(65.));
        set_scale(1.0);
        assert_eq!(at(252.).px(), px(252.));
    }

    #[test]
    fn only_what_breathes_follows_the_density() {
        let (row, icon) = (at(32.).breathes(28., 38.), at(16.));
        let seen = |density| {
            set_density(density);
            let gap = by_density([px(10.), px(13.), px(16.)]);
            (row.points(), (row * 2. - icon).points(), icon.points(), gap)
        };
        assert_eq!(seen(Density::Tight), (28., 40., 16., px(10.)));
        assert_eq!(seen(Density::Roomy), (38., 60., 16., px(16.)));
        assert_eq!(seen(Density::Usual), (32., 48., 16., px(13.)));
    }

    #[test]
    fn letters_never_outgrow_the_width_that_was_made_for_them() {
        for percent in ade_core::TEXT_SIZES {
            set_scale(f32::from(percent) / 100.0);
            for letters in [11., 12., 13., 14., 15., 16., 20., 24., 28.] {
                let asked = letters * scale();
                let given: AbsoluteLength = at(letters).into();
                let given = f32::from(given.to_pixels(px(15.)));
                assert!(given <= asked + 0.001, "{letters} at {percent}: {given}");
            }
        }
        set_scale(1.0);
    }
}
