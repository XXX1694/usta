use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Div, Pixels, canvas, div, fill, point, px, size, white};
use qrcode::{Color, EcLevel, QrCode};

const MODULE: Pixels = px(3.);
const QUIET: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modules {
    width: usize,
    dark: Rc<[bool]>,
}

pub fn modules(link: &str) -> Option<Modules> {
    let code = QrCode::with_error_correction_level(link, EcLevel::M).ok()?;
    let dark = code.to_colors();
    Some(Modules {
        width: code.width(),
        dark: dark.into_iter().map(|color| color == Color::Dark).collect(),
    })
}

impl Modules {
    fn is_dark(&self, column: usize, row: usize) -> bool {
        self.dark.get(row * self.width + column) == Some(&true)
    }

    fn runs(&self) -> Vec<(usize, usize, usize)> {
        let mut runs = Vec::new();
        for row in 0..self.width {
            let mut from = None;
            for column in 0..=self.width {
                let is_dark = column < self.width && self.is_dark(column, row);
                match (is_dark, from) {
                    (true, None) => from = Some(column),
                    (false, Some(start)) => {
                        runs.push((row, start, column - start));
                        from = None;
                    }
                    _ => {}
                }
            }
        }
        runs
    }
}

#[allow(clippy::cast_precision_loss)]
fn long(modules: usize) -> Pixels {
    MODULE * modules as f32
}

pub fn picture(modules: &Modules) -> Div {
    let whole = long(modules.width + 2 * QUIET);
    let runs = modules.runs();
    let ink = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, _| {
            for (row, column, length) in &runs {
                let corner = point(long(column + QUIET), long(row + QUIET));
                let line = Bounds::new(bounds.origin + corner, size(long(*length), MODULE));
                window.paint_quad(fill(line, gpui_kit::black()));
            }
        },
    );
    div()
        .flex_none()
        .size(whole)
        .bg(white())
        .child(ink.size_full())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = "https://claude.ai/code/session_01AbCdEfGhIjKlMnOpQrStUv";

    #[test]
    fn a_link_of_a_session_is_a_picture_of_33_modules_with_its_three_eyes() {
        let code = modules(LINK).unwrap();
        assert_eq!(code.width, 33);
        assert_eq!(code.dark.len(), 33 * 33);
        let eye = |column: usize, row: usize| {
            let ring = (0..7).all(|step| code.is_dark(column + step, row));
            ring && code.is_dark(column + 3, row + 3) && !code.is_dark(column + 1, row + 1)
        };
        assert!(eye(0, 0) && eye(26, 0) && eye(0, 26));
        assert!(!eye(26, 26));
    }

    #[test]
    fn dark_modules_beside_each_other_are_one_line() {
        let code = modules(LINK).unwrap();
        let painted: usize = code.runs().iter().map(|(_, _, length)| length).sum();
        let dark = code.dark.iter().filter(|dark| **dark).count();
        assert_eq!(painted, dark);
        assert!(code.runs().len() < dark);
        assert_eq!(code.runs()[0], (0, 0, 7), "the first eye begins it");
    }
}
