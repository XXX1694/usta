use image::RgbImage;

use super::{Rect, changed};

const AGREE: usize = 2;
const MOST_LOOKS: usize = 9;
const TOO_MUCH: f32 = 0.3;
const RESTLESS: &str = "the screen never came to rest";

fn is_another_screen(before: &RgbImage, after: &RgbImage, moved: &[Rect]) -> bool {
    let (width, height) = after.dimensions();
    let area: u64 = moved
        .iter()
        .map(|rect| u64::from(rect.width()) * u64::from(rect.height()))
        .sum();
    let whole = u64::from(width) * u64::from(height);
    before.dimensions() != after.dimensions() || area as f32 > whole as f32 * TOO_MUCH
}

pub(crate) fn calm(
    mut take: impl FnMut() -> Result<RgbImage, String>,
    mut waits: impl FnMut() -> Result<(), String>,
) -> Result<(RgbImage, Vec<Rect>), String> {
    let mut last = take()?;
    let mut moves = Vec::new();
    let mut agree = 0;
    for _ in 0..MOST_LOOKS {
        waits()?;
        let next = take()?;
        let moved = changed(&last, &next, &[]);
        if is_another_screen(&last, &next, &moved) {
            moves.clear();
            agree = 0;
        } else {
            moves.extend(moved);
            agree += 1;
        }
        last = next;
        if agree == AGREE {
            return Ok((last, moves));
        }
    }
    Err(RESTLESS.to_owned())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use image::Rgb;

    use super::*;

    fn picture(ground: u8, caret: bool) -> RgbImage {
        RgbImage::from_fn(200, 400, |x, y| match (x, y) {
            (50..53, 100..120) if caret => Rgb([20, 200, 180]),
            _ => Rgb([ground; 3]),
        })
    }

    fn looked(shown: impl Fn(usize) -> RgbImage) -> (Result<(RgbImage, Vec<Rect>), String>, usize) {
        let taken = Cell::new(0);
        let take = || {
            taken.set(taken.get() + 1);
            Ok(shown(taken.get()))
        };
        (calm(take, || Ok(())), taken.get())
    }

    #[test]
    fn a_still_screen_is_taken_after_three_looks_and_nothing_on_it_moves() {
        let (looked, taken) = looked(|_| picture(240, false));
        assert_eq!(looked.map(|(_, moves)| moves), Ok(Vec::new()));
        assert_eq!(taken, 3);
    }

    #[test]
    fn a_caret_that_blinks_is_known_to_move_by_itself() {
        let (looked, _) = looked(|at| picture(240, at % 2 == 0));
        let moves = looked.map(|(_, moves)| moves).unwrap_or_default();
        assert!(!moves.is_empty());
        assert!(moves.iter().all(|it| it.left == 50 && it.top == 100));
    }

    #[test]
    fn a_screen_that_still_comes_in_is_waited_for() {
        let (looked, taken) = looked(|at| picture(if at < 4 { at as u8 * 60 } else { 240 }, false));
        assert_eq!(looked.map(|(it, _)| it.get_pixel(0, 0).0), Ok([240; 3]));
        assert_eq!(taken, 6);
    }

    #[test]
    fn a_film_has_no_still() {
        let (looked, _) = looked(|at| picture((at * 40 % 250) as u8, false));
        assert_eq!(looked.err().as_deref(), Some(RESTLESS));
    }
}
