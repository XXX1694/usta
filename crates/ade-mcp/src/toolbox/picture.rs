use std::io::Cursor;

use ade_devices::Frame;
use image::imageops::FilterType;
use image::{ImageFormat, ImageReader};

const LONGEST_SIDE: u32 = 1568;

fn longest_side(bytes: &[u8]) -> Option<u32> {
    let reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let (width, height) = reader.into_dimensions().ok()?;
    Some(width.max(height))
}

fn scaled(bytes: &[u8]) -> Option<Vec<u8>> {
    let picture = image::load_from_memory_with_format(bytes, ImageFormat::Png).ok()?;
    let smaller = picture.resize(LONGEST_SIDE, LONGEST_SIDE, FilterType::Triangle);
    let mut encoded = Cursor::new(Vec::new());
    smaller.write_to(&mut encoded, ImageFormat::Png).ok()?;
    Some(encoded.into_inner())
}

pub(super) fn fitted(frame: Frame) -> (Frame, bool) {
    if longest_side(&frame.bytes).is_none_or(|side| side <= LONGEST_SIDE) {
        return (frame, false);
    }
    match scaled(&frame.bytes) {
        Some(bytes) => (Frame::png(bytes), true),
        None => (frame, false),
    }
}
