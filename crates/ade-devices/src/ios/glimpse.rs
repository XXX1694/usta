use std::thread;
use std::time::{Duration, Instant};

use image::RgbImage;

use crate::live::{Live, Pace, State};
use crate::tree::Bounds;

const DIFFERS: u8 = 6;
const BLANK_ROWS: i32 = 2;
const BLANK_COLUMNS: i32 = 8;
const FRAME: i32 = 3;
const TALL: i32 = 60;
const DEEPEST: u8 = 12;
const SMALLEST: i32 = 3;
const AROUND: i32 = 3;
const WAKES_WITHIN: Duration = Duration::from_millis(80);
const GLANCE: Duration = Duration::from_millis(2);

pub(super) struct Glimpse {
    picture: RgbImage,
    width: i32,
    height: i32,
    drawn: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cut {
    Rows,
    Columns,
}

impl Cut {
    fn other(self) -> Self {
        match self {
            Cut::Rows => Cut::Columns,
            Cut::Columns => Cut::Rows,
        }
    }
}

impl Glimpse {
    pub(super) fn of_the(live: &Live, screen: (i32, i32)) -> Option<Self> {
        if live.status().borrow().state != State::Live {
            return None;
        }
        let was_watched = live.is_watched();
        let view = live.guest();
        let mut pictures = view.pictures();
        pictures.borrow_and_update();
        view.pace(Pace::Full);
        let asked = Instant::now();
        while !was_watched && !pictures.has_changed().ok()? && asked.elapsed() < WAKES_WITHIN {
            thread::sleep(GLANCE);
        }
        let newest = pictures.borrow().clone().filter(|picture| !picture.lasts)?;
        let longest = screen.0.max(screen.1);
        let glimpse = Self::of(newest.small(longest.cast_unsigned())?);
        let fits = (glimpse.width - screen.0).abs() <= 1 && (glimpse.height - screen.1).abs() <= 1;
        fits.then_some(glimpse)
    }

    pub(super) fn of(picture: RgbImage) -> Self {
        let (width, height) = picture.dimensions();
        let differ = |x: u32, y: u32, other: (u32, u32)| {
            let one = picture.get_pixel_checked(x, y);
            let other = picture.get_pixel_checked(other.0, other.1);
            one.zip(other).is_some_and(|(one, other)| {
                let mut pairs = one.0.iter().zip(other.0);
                pairs.any(|(one, other)| one.abs_diff(other) > DIFFERS)
            })
        };
        let drawn = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| differ(x, y, (x + 1, y)) || differ(x, y, (x, y + 1)))
            .collect();
        Self {
            picture,
            width: width.cast_signed(),
            height: height.cast_signed(),
            drawn,
        }
    }

    pub(super) fn looks_the_same_in(&self, area: Bounds, before: &Self) -> bool {
        let one = |glimpse: &Self, x: i32, y: i32| {
            let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
            glimpse.picture.get_pixel_checked(x, y).copied()
        };
        let rows = area.y - AROUND..area.y + area.height + AROUND;
        rows.flat_map(|y| (area.x - AROUND..area.x + area.width + AROUND).map(move |x| (x, y)))
            .all(|(x, y)| one(self, x, y) == one(before, x, y))
    }

    pub(super) fn things_in(&self, area: Bounds) -> Vec<Bounds> {
        let mut found = Vec::new();
        if let Some(area) = self.shrunk(area) {
            self.cut(area, Cut::Rows, DEEPEST, &mut found);
        }
        found
    }

    fn is_drawn(&self, x: i32, y: i32) -> bool {
        let inside = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        inside && self.drawn[(y * self.width + x) as usize]
    }

    fn row_is_blank(&self, area: Bounds, y: i32) -> bool {
        (area.x..area.x + area.width).all(|x| !self.is_drawn(x, y))
    }

    fn column_is_blank(&self, area: Bounds, x: i32) -> bool {
        (area.y..area.y + area.height).all(|y| !self.is_drawn(x, y))
    }

    fn shrunk(&self, area: Bounds) -> Option<Bounds> {
        let rows = || area.y..area.y + area.height;
        let columns = || area.x..area.x + area.width;
        let top = rows().find(|y| !self.row_is_blank(area, *y))?;
        let bottom = rows().rev().find(|y| !self.row_is_blank(area, *y))?;
        let left = columns().find(|x| !self.column_is_blank(area, *x))?;
        let right = columns().rev().find(|x| !self.column_is_blank(area, *x))?;
        Some(Bounds {
            x: left,
            y: top,
            width: right - left + 1,
            height: bottom - top + 1,
        })
    }

    fn pieces(&self, area: Bounds, cut: Cut) -> Vec<Bounds> {
        let (from, length, gap) = match cut {
            Cut::Rows => (area.y, area.height, BLANK_ROWS),
            Cut::Columns => {
                let words_apart = area.height.min(TALL) / 2;
                (area.x, area.width, BLANK_COLUMNS.max(words_apart))
            }
        };
        let is_blank = |at: i32| match cut {
            Cut::Rows => self.row_is_blank(area, at),
            Cut::Columns => self.column_is_blank(area, at),
        };
        let mut pieces = Vec::new();
        let (mut start, mut end) = (from, from);
        for at in (from..from + length).filter(|at| !is_blank(*at)) {
            if at - end >= gap && end > start {
                pieces.push((start, end));
                start = at;
            }
            end = at + 1;
        }
        pieces.push((start, end));
        let piece = |(start, end): (i32, i32)| match cut {
            Cut::Rows => Bounds {
                y: start,
                height: end - start,
                ..area
            },
            Cut::Columns => Bounds {
                x: start,
                width: end - start,
                ..area
            },
        };
        pieces.into_iter().map(piece).collect()
    }

    fn cut(&self, area: Bounds, first: Cut, deeper: u8, found: &mut Vec<Bounds>) {
        for way in [first, first.other()] {
            let pieces = self.pieces(area, way);
            if pieces.len() > 1 && deeper > 0 {
                for piece in pieces.into_iter().filter_map(|piece| self.shrunk(piece)) {
                    self.cut(piece, way.other(), deeper - 1, found);
                }
                return;
            }
        }
        if area.width >= SMALLEST && area.height >= SMALLEST {
            found.push(area);
        }
        if area.height > TALL && deeper > 0 {
            let inside = Bounds {
                x: area.x + FRAME,
                y: area.y + FRAME,
                width: area.width - 2 * FRAME,
                height: area.height - 2 * FRAME,
            };
            if let Some(inside) = self.shrunk(inside) {
                self.cut(inside, Cut::Rows, deeper - 1, found);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    const WHOLE: Bounds = Bounds {
        x: 0,
        y: 0,
        width: 200,
        height: 300,
    };

    fn blank() -> RgbImage {
        RgbImage::from_pixel(200, 300, Rgb([255; 3]))
    }

    fn paint(picture: &mut RgbImage, [x, y, width, height]: [u32; 4], shade: u8) {
        for down in y..y + height {
            for across in x..x + width {
                picture.put_pixel(across, down, Rgb([shade; 3]));
            }
        }
    }

    fn write(picture: &mut RgbImage, x: u32, y: u32, words: &[u32]) {
        let mut at = x;
        for letters in words {
            for letter in 0..*letters {
                paint(picture, [at + letter * 6, y, 3, 11], 20);
            }
            at += letters * 6 + 4;
        }
    }

    #[test]
    fn lines_buttons_and_what_a_frame_holds_are_found_apart() {
        let mut page = blank();
        write(&mut page, 10, 10, &[5, 7]);
        for row in 0..3 {
            write(&mut page, 10, 40 + row * 18, &[5, 1]);
            paint(&mut page, [90, 38 + row * 18, 50, 15], 235);
        }
        paint(&mut page, [10, 120, 180, 100], 200);
        paint(&mut page, [11, 121, 178, 98], 255);
        write(&mut page, 30, 140, &[6]);
        write(&mut page, 30, 180, &[4, 4]);

        let found = Glimpse::of(page).things_in(WHOLE);

        let near = |x: i32, y: i32| {
            let is_there = |it: &&Bounds| {
                let middle = it.center();
                (middle.0 - x).abs() < 8 && (middle.1 - y).abs() < 6
            };
            found.iter().filter(is_there).count()
        };
        assert_eq!(near(47, 15), 1, "the heading in one piece: {found:?}");
        for row in 0..3 {
            assert_eq!(near(29, 45 + row * 18), 1, "{found:?}");
            assert_eq!(near(115, 45 + row * 18), 1, "{found:?}");
        }
        assert_eq!((near(47, 145), near(55, 185)), (1, 1), "{found:?}");
        assert!(found.len() <= 11, "{found:?}");
    }

    #[test]
    fn an_empty_page_has_nothing_to_ask_about() {
        assert!(Glimpse::of(blank()).things_in(WHOLE).is_empty());
    }
}
