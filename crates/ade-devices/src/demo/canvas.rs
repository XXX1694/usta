use std::collections::HashMap;
use std::io::{self, Cursor};
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use image::imageops;
use image::{ImageFormat, RgbaImage};

use super::Screen;
use super::world::{Look, Scene};
use crate::error::DeviceError;
use crate::live::{Memory, Picture, Turn};

pub(super) const WIDTH: usize = 1206;
pub(super) const HEIGHT: usize = 2622;
const PIXEL: usize = 4;
const ROW: usize = WIDTH * PIXEL;
const STRIDE: usize = ROW.next_multiple_of(16);
const LIST: Range<usize> = 806..2358;
const LYING_LIST: Range<usize> = 160..WIDTH;
const LYING_TITLE: usize = 188;
const LYING_FROM: usize = (HEIGHT - WIDTH) / 2;
const ABOVE_THE_TRIPS: Range<usize> = 806..852;
const TWO_TRIPS: Range<usize> = 852..2082;
const PAIRS: usize = 4;
const LINES: usize =
    ABOVE_THE_TRIPS.end - ABOVE_THE_TRIPS.start + PAIRS * (TWO_TRIPS.end - TWO_TRIPS.start);
const BEHIND: [u8; PIXEL] = [245, 245, 247, 255];
const DARK: [u8; PIXEL] = [0, 0, 0, 255];
const SPARE: usize = 6;
const LOST: (Range<usize>, Range<usize>) = (795..1104, 426..564);
const BESIDE_THE_LOST: usize = 12;

pub(super) const LONGEST_WAY: f32 = LINES as f32;

type Pixels = Arc<Vec<u8>>;
type Name = (Screen, bool, Look);

pub(super) fn list_on(turn: Turn) -> Range<usize> {
    if turn.is_sideways() { LYING_LIST } else { LIST }
}

fn kept(name: Name, make: impl FnOnce() -> Vec<u8>) -> Pixels {
    static KEPT: OnceLock<Mutex<HashMap<Name, Pixels>>> = OnceLock::new();
    let kept = KEPT.get_or_init(Mutex::default);
    let known = |kept: &Mutex<HashMap<Name, Pixels>>| {
        let kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.get(&name).cloned()
    };
    if let Some(pixels) = known(kept) {
        return pixels;
    }
    let made = Arc::new(make());
    let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(kept.entry(name).or_insert(made))
}

fn upright(screen: Screen, look: Look) -> Pixels {
    kept((screen, false, look), || {
        if look != Look::default() {
            return changed(&upright(screen, Look::default()), screen, look);
        }
        image::load_from_memory_with_format(screen.picture(), ImageFormat::Png)
            .map(|picture| picture.into_rgba8().into_raw())
            .unwrap_or_else(|_| DARK.repeat(WIDTH * HEIGHT))
    })
}

fn changed(usual: &[u8], screen: Screen, look: Look) -> Vec<u8> {
    let mut pixels = usual.to_vec();
    if look.short && screen == Screen::Trips {
        let (across, down) = LOST;
        for y in down {
            let from = (y * WIDTH + across.start - BESIDE_THE_LOST) * PIXEL;
            let behind = [pixels[from], pixels[from + 1], pixels[from + 2], u8::MAX];
            let row = &mut pixels[(y * WIDTH + across.start) * PIXEL..];
            for pixel in row.as_chunks_mut::<PIXEL>().0.iter_mut().take(across.len()) {
                *pixel = behind;
            }
        }
    }
    if look.dark {
        for [red, green, blue, _] in pixels.as_chunks_mut::<PIXEL>().0 {
            let ends = (*red).max(*green).max(*blue).abs_diff(u8::MAX);
            let least = (*red).min(*green).min(*blue);
            let turned = |part: u8| part - least + ends;
            (*red, *green, *blue) = (turned(*red), turned(*green), turned(*blue));
        }
    }
    pixels
}

pub(super) fn shown_at(scene: Scene, y: f32, is_a_trip: bool) -> Vec<f32> {
    let list = list_on(scene.turn);
    if is_a_trip {
        let from = list.start as f32 + y - ABOVE_THE_TRIPS.start as f32 - scene.offset;
        let pairs = (0..PAIRS).map(|pair| from + (pair * TWO_TRIPS.len()) as f32);
        return pairs.collect();
    }
    let hidden = match (scene.is_turned(), scene.screen) {
        (false, _) => 0,
        (true, Screen::Trips) => LYING_TITLE,
        (true, _) => LYING_FROM,
    };
    vec![y - hidden as f32]
}

pub(super) fn shown_from(scene: Scene) -> f32 {
    if scene.is_turned() {
        LYING_FROM as f32
    } else {
        0.0
    }
}

fn line(at: usize) -> usize {
    let above = ABOVE_THE_TRIPS.len();
    if at < above {
        ABOVE_THE_TRIPS.start + at
    } else {
        TWO_TRIPS.start + (at - above) % TWO_TRIPS.len()
    }
}

fn lying(screen: Screen, look: Look) -> Pixels {
    kept((screen, true, look), || {
        let source = upright(screen, look);
        let is_a_list = screen == Screen::Trips;
        let long = if is_a_list {
            LYING_LIST.start + LINES
        } else {
            WIDTH
        };
        let mut turned = Vec::with_capacity(WIDTH * long * PIXEL);
        for x in 0..WIDTH {
            for y in 0..long {
                let from = match (is_a_list, y.checked_sub(LYING_LIST.start)) {
                    (true, Some(at)) => line(at),
                    (true, None) => LYING_TITLE + y,
                    (false, _) => LYING_FROM + y,
                };
                let at = from * ROW + x * PIXEL;
                turned.extend_from_slice(&source[at..at + PIXEL]);
            }
        }
        turned
    })
}

fn draw(scene: Scene, rows: &mut [u8]) {
    if scene.locked {
        for pixel in rows.as_chunks_mut::<PIXEL>().0 {
            *pixel = DARK;
        }
    } else if scene.is_turned() {
        draw_lying(scene, rows);
    } else {
        draw_upright(scene, rows);
    }
}

fn draw_upright(scene: Scene, rows: &mut [u8]) {
    let source = upright(scene.screen, scene.look);
    let offset = scene.offset.round() as usize;
    let scrolled = scene.screen == Screen::Trips;
    for (y, row) in rows.chunks_mut(STRIDE).enumerate().take(HEIGHT) {
        let from = if scrolled && LIST.contains(&y) {
            line(y - LIST.start + offset)
        } else {
            y
        };
        row[..ROW].copy_from_slice(&source[from * ROW..(from + 1) * ROW]);
    }
}

fn draw_lying(scene: Scene, rows: &mut [u8]) {
    let source = lying(scene.screen, scene.look);
    let is_a_list = scene.screen == Screen::Trips;
    let long = source.len() / PIXEL / WIDTH;
    let list = LYING_LIST.start * PIXEL;
    let offset = scene.offset.round() as usize * PIXEL;
    for (from_the_right, row) in rows.chunks_mut(STRIDE).enumerate().take(HEIGHT) {
        let across = HEIGHT - 1 - from_the_right;
        let Some(x) = across.checked_sub(LYING_FROM).filter(|x| *x < WIDTH) else {
            for pixel in row[..ROW].as_chunks_mut::<PIXEL>().0 {
                *pixel = BEHIND;
            }
            continue;
        };
        let column = &source[x * long * PIXEL..(x + 1) * long * PIXEL];
        if is_a_list {
            row[..list].copy_from_slice(&column[..list]);
            let shown = list + offset..offset + ROW;
            row[list..ROW].copy_from_slice(&column[shown]);
        } else {
            row[..ROW].copy_from_slice(&column[..ROW]);
        }
    }
}

pub(super) fn photograph(scene: Scene) -> Result<Vec<u8>, DeviceError> {
    let mut rows = vec![0; STRIDE * HEIGHT];
    draw(scene, &mut rows);
    let tight = rows.chunks(STRIDE).flat_map(|row| &row[..ROW]).copied();
    let unread = || DeviceError::Parse("the demo phone drew no picture".to_owned());
    let picture = RgbaImage::from_raw(WIDTH as u32, HEIGHT as u32, tight.collect());
    let mut picture = picture.ok_or_else(unread)?;
    if scene.is_turned() {
        picture = imageops::rotate90(&picture);
    }
    let mut encoded = Cursor::new(Vec::new());
    picture
        .write_to(&mut encoded, ImageFormat::Png)
        .map_err(|error| DeviceError::Parse(error.to_string()))?;
    Ok(encoded.into_inner())
}

#[derive(Default)]
pub(super) struct Canvas {
    sheets: Vec<Arc<Memory>>,
}

impl Canvas {
    pub(super) fn picture(&mut self, scene: Scene) -> Result<Picture, DeviceError> {
        let mut sheet = self.free_sheet()?;
        if let Some(memory) = Arc::get_mut(&mut sheet) {
            draw(scene, memory.bytes_mut());
        }
        self.sheets.push(Arc::clone(&sheet));
        let size = (WIDTH as u32, HEIGHT as u32);
        Ok(Picture::rgba(sheet, size, STRIDE)?.turned(scene.turn))
    }

    fn free_sheet(&mut self) -> io::Result<Arc<Memory>> {
        let free = self
            .sheets
            .iter()
            .position(|sheet| Arc::strong_count(sheet) == 1);
        if let Some(at) = free {
            return Ok(self.sheets.swap_remove(at));
        }
        if self.sheets.len() >= SPARE {
            self.sheets.clear();
        }
        Ok(Arc::new(Memory::blank(STRIDE * HEIGHT)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rows: &[u8], x: usize, y: usize) -> &[u8] {
        &rows[y * STRIDE + x * PIXEL..][..PIXEL]
    }

    fn drawn(scene: Scene) -> Vec<u8> {
        let mut rows = vec![0; STRIDE * HEIGHT];
        draw(scene, &mut rows);
        rows
    }

    #[test]
    fn a_scrolled_list_moves_under_a_head_that_stays() {
        let still = drawn(Scene::of(Screen::Trips));
        let source = upright(Screen::Trips, Look::default());
        assert_eq!(&still[..ROW], &source[..ROW]);
        let moved = drawn(Scene {
            offset: 100.0,
            ..Scene::of(Screen::Trips)
        });
        for y in [300, 700, 2400] {
            assert_eq!(pixel(&moved, 300, y), pixel(&still, 300, y), "{y}");
        }
        for y in [900, 1200, 1900] {
            assert_eq!(pixel(&moved, 300, y), pixel(&still, 300, y + 100), "{y}");
        }
        let end = LONGEST_WAY - LIST.len() as f32;
        drawn(Scene {
            offset: end,
            ..Scene::of(Screen::Trips)
        });
    }

    #[test]
    fn a_dark_screen_turns_light_into_dark_and_a_short_one_lacks_a_button() {
        let look = |dark, short| {
            drawn(Scene {
                look: Look { dark, short },
                ..Scene::of(Screen::Trips)
            })
        };
        let (usual, dark, short) = (look(false, false), look(true, false), look(false, true));
        assert!(pixel(&usual, 20, 300)[0] > 230 && pixel(&dark, 20, 300)[0] < 30);
        assert_eq!(pixel(&usual, 830, 500), [255, 255, 255, 255]);
        assert_eq!(pixel(&short, 830, 500), pixel(&short, 760, 500));
        assert_eq!(pixel(&short, 300, 1200), pixel(&usual, 300, 1200));
    }

    #[test]
    fn a_turned_list_lies_on_its_side_and_scrolls_too() {
        let turned = |offset| {
            drawn(Scene {
                offset,
                turn: Turn::Quarter,
                ..Scene::of(Screen::Trips)
            })
        };
        let (still, moved) = (turned(0.0), turned(100.0));
        let shown = |rows: &[u8], x: usize, y: usize| pixel(rows, y, HEIGHT - 1 - x).to_vec();
        let upright = drawn(Scene::of(Screen::Trips));
        assert_eq!(
            shown(&still, LYING_FROM + 300, LYING_LIST.start + 200),
            pixel(&upright, 300, LIST.start + 200)
        );
        assert_eq!(
            shown(&moved, LYING_FROM + 300, 400),
            shown(&still, LYING_FROM + 300, 500)
        );
        assert_eq!(shown(&still, 10, 10), BEHIND);
        for screen in Screen::ALL {
            drawn(Scene {
                turn: Turn::Quarter,
                ..Scene::of(screen)
            });
        }
    }
}
