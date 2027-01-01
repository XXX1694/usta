use super::{Unclean, dashes, no};

const OWN_UNITS: &str = "A pattern needs patternUnits=\"userSpaceOnUse\", with its width and \
                         height in the units of the picture, for example <pattern id=\"p\" \
                         patternUnits=\"userSpaceOnUse\" width=\"8\" height=\"8\">.";
const TOO_LARGE: &str = "The tile of a pattern is larger than the picture, once the transforms \
                         around it are counted: give the pattern a small width and height, and \
                         use it outside a <symbol>, a <marker> and a nested <svg> with a viewBox.";
const TOO_SMALL: &str = "The tile of a pattern is smaller than a pixel, so it would paint \
                         nothing: give the pattern its width and height in the units of the \
                         picture, for example width=\"8\" height=\"8\".";
const PIXEL: f64 = 0.5;

#[derive(Clone, Copy, Default)]
pub(super) struct Tiles {
    largest: f64,
    thinnest: Option<f64>,
}

impl Tiles {
    pub(super) fn of<'a>(
        told: impl Fn(&str) -> Option<&'a str>,
        sides: (f64, f64),
    ) -> Result<Self, Unclean> {
        if told("patternUnits") != Some("userSpaceOnUse") {
            return no(OWN_UNITS);
        }
        let wide = told("width").map_or(0.0, |it| dashes::length(it, sides.0));
        let tall = told("height").map_or(0.0, |it| dashes::length(it, sides.1));
        let grown = told("patternTransform").map_or(1.0, dashes::grown);
        Ok(Self {
            largest: wide * tall * grown * grown,
            thinnest: Some(wide.min(tall) * grown),
        })
    }

    pub(super) fn takes(&mut self, other: Tiles) {
        self.largest = self.largest.max(other.largest);
        self.thinnest = match (self.thinnest, other.thinnest) {
            (Some(own), Some(theirs)) => Some(own.min(theirs)),
            (own, theirs) => own.or(theirs),
        };
    }

    pub(super) fn is_any(&self) -> bool {
        self.thinnest.is_some()
    }

    pub(super) fn grows(&mut self, by: f64) {
        self.largest *= by * by;
        self.thinnest = self.thinnest.map(|side| side * by);
    }

    pub(super) fn outgrows_every_picture(&mut self) {
        self.largest = f64::INFINITY;
    }

    pub(super) fn breaks(&self, sides: (f64, f64), is_kept: bool) -> Option<&'static str> {
        if self.largest > sides.0 * sides.1 {
            Some(TOO_LARGE)
        } else if !is_kept && self.thinnest.is_some_and(|side| side < PIXEL) {
            Some(TOO_SMALL)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
