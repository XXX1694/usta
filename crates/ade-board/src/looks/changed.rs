use image::RgbImage;

use super::Rect;
use super::shifted::{is_another_still, moved_by};

const CELLS_ACROSS: u32 = 96;
const SMALLEST_CELL: u32 = 4;
pub(super) const TONE: u8 = 10;
const SHARE_OF_A_CELL: f32 = 0.1;
const REACH: u32 = 2;
const MOST: usize = 12;

struct Grid {
    cell: u32,
    across: u32,
    down: u32,
    size: (u32, u32),
}

impl Grid {
    fn over(size: (u32, u32)) -> Self {
        let cell = (size.0.min(size.1) / CELLS_ACROSS).max(SMALLEST_CELL);
        Self {
            cell,
            across: size.0.div_ceil(cell),
            down: size.1.div_ceil(cell),
            size,
        }
    }

    fn rect(&self, (x, y): (u32, u32)) -> Rect {
        Rect {
            left: x * self.cell,
            top: y * self.cell,
            right: ((x + 1) * self.cell).min(self.size.0),
            bottom: ((y + 1) * self.cell).min(self.size.1),
        }
    }

    fn index(&self, (x, y): (u32, u32)) -> usize {
        (y * self.across + x) as usize
    }

    fn cells(&self) -> impl Iterator<Item = (u32, u32)> + use<> {
        let across = self.across;
        (0..self.down).flat_map(move |y| (0..across).map(move |x| (x, y)))
    }
}

fn is_another(before: &RgbImage, after: &RgbImage, rect: Rect) -> bool {
    let mut others = 0;
    for y in rect.top..rect.bottom {
        for x in rect.left..rect.right {
            let (one, other) = (before.get_pixel(x, y).0, after.get_pixel(x, y).0);
            let far = one
                .iter()
                .zip(other)
                .any(|(one, other)| one.abs_diff(other) > TONE);
            others += usize::from(far);
        }
    }
    is_enough(others, rect)
}

pub(super) fn is_enough(others: usize, cell: Rect) -> bool {
    let all = cell.width() * cell.height();
    others > 0 && others as f32 >= all as f32 * SHARE_OF_A_CELL
}

fn exact(before: &RgbImage, after: &RgbImage, rough: Rect, apart: &[Rect]) -> Rect {
    let mut found: Option<Rect> = None;
    for y in rough.top..rough.bottom {
        for x in rough.left..rough.right {
            let (one, other) = (before.get_pixel(x, y).0, after.get_pixel(x, y).0);
            let far = one
                .iter()
                .zip(other)
                .any(|(one, other)| one.abs_diff(other) > TONE);
            let here = Rect {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            };
            if far && !apart.iter().any(|apart| apart.meets(here)) {
                found = Some(found.map_or(here, |known| known.joined(here)));
            }
        }
    }
    found.unwrap_or(rough)
}

fn grouped(grid: &Grid, marked: &mut [bool]) -> Vec<Rect> {
    let mut groups = Vec::new();
    for start in grid.cells() {
        if !std::mem::take(&mut marked[grid.index(start)]) {
            continue;
        }
        let mut rect = grid.rect(start);
        let mut waiting = vec![start];
        while let Some((x, y)) = waiting.pop() {
            for near_y in y.saturating_sub(REACH)..=(y + REACH).min(grid.down - 1) {
                for near_x in x.saturating_sub(REACH)..=(x + REACH).min(grid.across - 1) {
                    let near = (near_x, near_y);
                    if std::mem::take(&mut marked[grid.index(near)]) {
                        rect = rect.joined(grid.rect(near));
                        waiting.push(near);
                    }
                }
            }
        }
        groups.push(rect);
    }
    groups
}

fn without_overlaps(mut rects: Vec<Rect>) -> Vec<Rect> {
    loop {
        let mut joined: Vec<Rect> = Vec::with_capacity(rects.len());
        for rect in &rects {
            match joined.iter_mut().find(|known| known.meets(*rect)) {
                Some(known) => *known = known.joined(*rect),
                None => joined.push(*rect),
            }
        }
        if joined.len() == rects.len() {
            return joined;
        }
        rects = joined;
    }
}

fn at_most(mut rects: Vec<Rect>, most: usize) -> Vec<Rect> {
    while rects.len() > most {
        let last = rects.pop().unwrap_or_default();
        let near = rects.iter_mut().min_by_key(|rect| {
            let away = |one: u32, other: u32| u64::from(one.abs_diff(other));
            away(rect.top, last.top) + away(rect.left, last.left)
        });
        if let Some(near) = near {
            *near = near.joined(last);
        }
    }
    rects
}

pub fn changed(before: &RgbImage, after: &RgbImage, apart: &[Rect]) -> Vec<Rect> {
    let size = after.dimensions();
    if before.dimensions() != size || size.0 == 0 || size.1 == 0 {
        return Vec::new();
    }
    let grid = Grid::over(size);
    let apart: Vec<Rect> = apart.iter().map(|it| it.grown(grid.cell, size)).collect();
    let cells: Vec<(u32, u32)> = grid.cells().collect();
    let mut marked: Vec<bool> = cells
        .iter()
        .map(|cell| {
            let rect = grid.rect(*cell);
            !apart.iter().any(|apart| apart.meets(rect)) && is_another(before, after, rect)
        })
        .collect();
    let first = marked.clone();
    let mut found = Vec::new();
    let mut still = vec![false; marked.len()];
    for rough in grouped(&grid, &mut marked) {
        let Some(shift) = moved_by(before, after, rough) else {
            found.push(rough);
            continue;
        };
        let inside = cells.iter().filter(|cell| rough.meets(grid.rect(**cell)));
        for cell in inside.filter(|cell| first[grid.index(**cell)]) {
            let is_another = is_another_still(before, after, grid.rect(*cell), shift);
            still[grid.index(*cell)] = is_another;
        }
    }
    found.extend(grouped(&grid, &mut still));
    let found = found.into_iter();
    let found = found.map(|rough| exact(before, after, rough, &apart));
    let mut found = at_most(without_overlaps(found.collect()), MOST);
    found.sort_by_key(|rect| (rect.top, rect.left));
    found
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    const SIZE: (u32, u32) = (390, 844);

    fn screen() -> RgbImage {
        RgbImage::from_fn(SIZE.0, SIZE.1, |x, y| match (x, y) {
            (20..370, 700..750) => Rgb([20, 20, 24]),
            (_, 100..102) => Rgb([200, 200, 205]),
            _ => Rgb([250, 250, 252]),
        })
    }

    fn painted(mut picture: RgbImage, rect: Rect, ink: [u8; 3]) -> RgbImage {
        for y in rect.top..rect.bottom {
            for x in rect.left..rect.right {
                picture.put_pixel(x, y, Rgb(ink));
            }
        }
        picture
    }

    fn rect(left: u32, top: u32, right: u32, bottom: u32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn a_button_of_another_colour_is_found_to_the_pixel() {
        let button = rect(20, 700, 370, 750);
        let loud = painted(screen(), button, [200, 30, 30]);
        assert_eq!(changed(&screen(), &loud, &[]), [button]);
        let hardly = painted(screen(), button, [20, 36, 24]);
        assert_eq!(changed(&screen(), &hardly, &[]), [button]);
    }

    #[test]
    fn the_same_picture_and_a_noise_nobody_sees_have_no_places() {
        assert!(changed(&screen(), &screen(), &[]).is_empty());
        let mut noisy = screen();
        for (at, pixel) in noisy.pixels_mut().enumerate() {
            pixel.0[at % 3] = pixel.0[at % 3].saturating_sub((at % 9) as u8);
        }
        noisy.put_pixel(200, 400, Rgb([0, 0, 0]));
        assert!(changed(&screen(), &noisy, &[]).is_empty());
    }

    #[test]
    fn letters_of_one_word_are_one_place_and_two_far_words_are_two() {
        let letters = (0..6).fold(screen(), |picture, at| {
            let left = 40 + at * 11;
            painted(picture, rect(left, 300, left + 7, 314), [30, 30, 30])
        });
        assert_eq!(changed(&screen(), &letters, &[]), [rect(40, 300, 102, 314)]);
        let two = painted(letters, rect(40, 500, 90, 514), [30, 30, 30]);
        assert_eq!(changed(&screen(), &two, &[]).len(), 2);
    }

    #[test]
    fn what_moves_by_itself_is_left_out_and_its_neighbour_is_not() {
        let clock = rect(30, 14, 80, 30);
        let title = rect(30, 60, 180, 84);
        let later = painted(screen(), clock, [10, 10, 10]);
        let later = painted(later, title, [10, 10, 10]);
        assert_eq!(changed(&screen(), &later, &[clock]), [title]);
    }

    #[test]
    fn pictures_of_two_sizes_are_never_compared() {
        let other = RgbImage::new(SIZE.0, SIZE.1 + 1);
        assert!(changed(&screen(), &other, &[]).is_empty());
    }

    #[test]
    fn a_screen_full_of_changes_has_a_dozen_places_at_most() {
        let busy = (0..8).fold(screen(), |picture, row| {
            (0..5).fold(picture, |picture, column| {
                let (left, top) = (10 + column * 76, 120 + row * 70);
                painted(picture, rect(left, top, left + 20, top + 20), [9, 9, 9])
            })
        });
        let places = changed(&screen(), &busy, &[]);
        assert!(!places.is_empty() && places.len() <= MOST, "{places:?}");
    }
}
