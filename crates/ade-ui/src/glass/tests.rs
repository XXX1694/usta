use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::Frame;
use ade_devices::live::{Feed, Grip, Live, Memory, Picture, Source, Turn};

use super::{Family, Glass, Pane, Shown, Way};

const RED: [u8; 4] = [220, 40, 30, 255];
const BLUE: [u8; 4] = [20, 60, 200, 255];

fn opened() -> (Live, Feed) {
    Live::open("", Source::best("A test", Grip::default()), |_, _| Ok(()))
}

fn halves(size: (u32, u32)) -> Memory {
    let mut memory = Memory::blank(size.0 as usize * size.1 as usize * 4).unwrap();
    let above = (size.0 * size.1 / 2) as usize;
    for (at, pixel) in memory
        .bytes_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        *pixel = if at < above { RED } else { BLUE };
    }
    memory
}

fn picture(size: (u32, u32)) -> Picture {
    Picture::rgba(Arc::new(halves(size)), size, size.0 as usize * 4).unwrap()
}

fn wait_for(pane: &Pane, done: impl Fn(&Shown) -> bool) -> Arc<Shown> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(shown) = pane.latest().filter(|shown| done(shown)) {
            return shown;
        }
        assert!(Instant::now() < deadline, "no picture was drawn");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[cfg(target_os = "macos")]
mod pixels {
    use objc2_core_video::{
        CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane,
        CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
        CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    };

    use super::super::{Painted, Shown};

    pub fn size(shown: &Shown) -> (usize, usize) {
        let Painted::Buffer(buffer) = &shown.painted else {
            panic!("not a buffer");
        };
        let raw = buffer.raw();
        assert_eq!(
            CVPixelBufferGetPixelFormatType(raw),
            u32::from_be_bytes(*b"420f")
        );
        (CVPixelBufferGetWidth(raw), CVPixelBufferGetHeight(raw))
    }

    pub fn colour(shown: &Shown, x: usize, y: usize) -> [u8; 3] {
        let Painted::Buffer(buffer) = &shown.painted else {
            panic!("not a buffer");
        };
        let raw = buffer.raw();
        let lock = CVPixelBufferLockFlags::ReadOnly;
        let byte = |plane: usize, x: usize, y: usize| unsafe {
            let start = CVPixelBufferGetBaseAddressOfPlane(raw, plane).cast::<u8>();
            let row = CVPixelBufferGetBytesPerRowOfPlane(raw, plane);
            f32::from(*start.add(y * row + x))
        };
        unsafe { CVPixelBufferLockBaseAddress(raw, lock) };
        let bright = byte(0, x * 2, y * 2);
        assert_eq!(bright, byte(0, x * 2 + 1, y * 2 + 1));
        let blue = byte(1, x * 2, y) - 127.5;
        let red = byte(1, x * 2 + 1, y) - 127.5;
        unsafe { CVPixelBufferUnlockBaseAddress(raw, lock) };
        [
            bright + 1.402 * red,
            bright - 0.344_14 * blue - 0.714_14 * red,
            bright + 1.772 * blue,
        ]
        .map(|value| value.round().clamp(0., 255.) as u8)
    }
}

#[cfg(target_os = "macos")]
fn is_near(found: [u8; 3], wanted: [u8; 4]) -> bool {
    found
        .iter()
        .zip(wanted)
        .all(|(found, wanted)| found.abs_diff(wanted) <= 3)
}

#[cfg(target_os = "macos")]
#[test]
fn a_picture_is_drawn_at_the_exact_size_and_keeps_its_colours() {
    let (live, feed) = opened();
    let mut pane = Glass::best().face(&live, Family::Other);
    feed.show(picture((120, 200)));
    std::thread::sleep(Duration::from_millis(30));
    assert!(pane.latest().is_none(), "nobody said how large");

    pane.aim((300, 107));
    let shown = wait_for(&pane, |_| true);
    let fit = Family::Other
        .body((120, 200))
        .fit((300, 107), (120, 200), Turn::Upright)
        .unwrap();
    let (width, height) = (fit.picture.width as usize, fit.picture.height as usize);
    assert_eq!(pixels::size(&shown), (width * 2, height * 2));
    assert!(is_near(pixels::colour(&shown, width / 2, 3), RED));
    assert!(is_near(pixels::colour(&shown, width / 2, height - 3), BLUE));

    pane.aim((600, 400));
    let larger = wait_for(&pane, |shown| pixels::size(shown).0 > width * 2);
    assert_eq!(larger.number(), shown.number());
}

#[cfg(target_os = "macos")]
#[test]
fn a_picture_that_lies_on_its_side_is_turned_upright() {
    let corners = |turn| {
        let (live, feed) = opened();
        let mut pane = Glass::best().face(&live, Family::Other);
        pane.aim((400, 400));
        feed.show(picture((120, 200)).turned(turn));
        let shown = wait_for(&pane, |_| true);
        let (width, height) = pixels::size(&shown);
        let (width, height) = (width / 2, height / 2);
        assert_eq!(turn.is_sideways(), width > height);
        let middle = (width / 2, height / 2);
        [
            pixels::colour(&shown, middle.0, 3),
            pixels::colour(&shown, width - 4, middle.1),
            pixels::colour(&shown, middle.0, height - 4),
            pixels::colour(&shown, 3, middle.1),
        ]
        .map(|found| is_near(found, RED))
    };
    let [top, _, bottom, _] = corners(Turn::Upright);
    assert_eq!((top, bottom), (true, false));
    let [_, right, _, left] = corners(Turn::Quarter);
    assert_eq!((right, left), (true, false));
    let [top, _, bottom, _] = corners(Turn::Half);
    assert_eq!((top, bottom), (false, true));
    let [_, right, _, left] = corners(Turn::ThreeQuarters);
    assert_eq!((right, left), (false, true));
}

#[cfg(target_os = "macos")]
#[test]
fn rows_that_metal_would_refuse_are_laid_out_again() {
    let (live, feed) = opened();
    let mut pane = Glass::best().face(&live, Family::Other);
    pane.aim((200, 200));
    feed.show(picture((45, 60)));
    let shown = wait_for(&pane, |_| true);
    let (width, _) = pixels::size(&shown);
    assert!(is_near(pixels::colour(&shown, width / 4, 3), RED));
}

#[test]
fn an_encoded_picture_is_read_away_from_the_other_screens() {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(40, 20, image::Rgba(BLUE))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let frame = Arc::new(Frame::png(bytes.into_inner()));
    for way in [Way::Best, Way::Plain] {
        let (live, feed) = opened();
        let mut pane = Glass::through(way).face(&live, Family::Page);
        pane.aim((100, 100));
        feed.show(Picture::encoded(Arc::clone(&frame)).unwrap());
        let shown = wait_for(&pane, |_| true);
        assert_eq!((shown.size, shown.number()), ((40, 20), 1));
        assert_eq!(shown.image().is_some(), way == Way::Plain);
    }
}

#[test]
fn the_newest_of_many_pictures_is_shown_and_none_waits_in_a_line() {
    let (live, feed) = opened();
    let mut pane = Glass::best().face(&live, Family::Other);
    pane.aim((200, 200));
    for _ in 0..300 {
        feed.show(picture((40, 60)));
    }
    let since_the_last = RefCell::new(BTreeSet::new());
    wait_for(&pane, |shown| {
        since_the_last.borrow_mut().insert(shown.number());
        shown.number() == 300
    });
    let since_the_last = since_the_last.into_inner();
    assert!(since_the_last.len() <= 3, "{since_the_last:?}");
    drop(live);
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(pane.latest().map(|shown| shown.number()), Some(300));
}

fn broken(size: (u32, u32)) -> Picture {
    Picture {
        size: (size.0, size.1 * 2),
        ..picture(size)
    }
}

#[test]
fn a_picture_that_cannot_be_drawn_stops_nobody_else_and_is_tried_once() {
    for way in [Way::Best, Way::Plain] {
        let glass = Glass::through(way);
        let ((bad, bad_feed), (good, good_feed)) = (opened(), opened());
        let mut bad_pane = glass.face(&bad, Family::Other);
        let mut good_pane = glass.face(&good, Family::Other);
        bad_pane.aim((200, 200));
        good_pane.aim((200, 200));
        bad_feed.show(broken((40, 60)));
        good_feed.show(picture((40, 60)));
        wait_for(&good_pane, |shown| shown.number() == 1);

        let mut trouble = bad_pane.trouble();
        let deadline = Instant::now() + Duration::from_secs(5);
        while trouble.borrow_and_update().is_none() {
            assert!(Instant::now() < deadline, "{way:?}: nobody said a word");
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(trouble.has_changed().ok(), Some(false), "tried again");
        assert!(bad_pane.latest().is_none());

        good_feed.show(picture((40, 60)));
        wait_for(&good_pane, |shown| shown.number() == 2);
        bad_feed.show(picture((40, 60)));
        wait_for(&bad_pane, |shown| shown.number() == 2);
        assert!(trouble.borrow().is_none(), "{way:?}: the trouble is over");
    }
}
