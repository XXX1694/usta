use std::io::Cursor;

use image::{DynamicImage, ImageFormat};
use serde::Deserialize;
use serde_json::Value;

use crate::error::DeviceError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Panel {
    pub size: (i32, i32),
    pub rotation: u32,
}

#[derive(Deserialize)]
struct Shown {
    width: f64,
    height: f64,
    #[serde(default)]
    rotation: u32,
}

pub(super) fn parse_panel(json: &str) -> Result<Panel, DeviceError> {
    let mut answer: Value = serde_json::from_str(json).map_err(unreadable)?;
    let shown = answer["data"]["result"]["activeScreen"].take();
    let shown: Shown = serde_json::from_value(shown).map_err(unreadable)?;
    Ok(Panel {
        size: (shown.width.round() as i32, shown.height.round() as i32),
        rotation: shown.rotation,
    })
}

pub(super) fn in_plain_words(error: DeviceError) -> DeviceError {
    match error {
        DeviceError::Failed { program, detail } => DeviceError::Failed {
            detail: complaint(&detail).unwrap_or(detail),
            program,
        },
        other => other,
    }
}

pub(super) fn upright(png: Vec<u8>, rotation: u32) -> Result<Vec<u8>, DeviceError> {
    let turn: fn(&DynamicImage) -> DynamicImage = match rotation {
        90 => DynamicImage::rotate90,
        180 => DynamicImage::rotate180,
        270 => DynamicImage::rotate270,
        _ => return Ok(png),
    };
    let picture = image::load_from_memory_with_format(&png, ImageFormat::Png).map_err(unread)?;
    let mut turned = Cursor::new(Vec::new());
    turn(&picture)
        .write_to(&mut turned, ImageFormat::Png)
        .map_err(unread)?;
    Ok(turned.into_inner())
}

fn complaint(json: &str) -> Option<String> {
    let answer: Value = serde_json::from_str(json).ok()?;
    answer["error"]["message"].as_str().map(str::to_owned)
}

fn unreadable(error: serde_json::Error) -> DeviceError {
    DeviceError::Parse(format!("the screens are not what axe prints: {error}"))
}

fn unread(error: image::ImageError) -> DeviceError {
    DeviceError::Parse(format!("the screenshot could not be turned: {error}"))
}
