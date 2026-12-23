use std::fmt;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Instant;

use image::ImageReader;
#[cfg(target_os = "macos")]
use objc2_core_foundation::CFRetained;
#[cfg(target_os = "macos")]
use objc2_io_surface::IOSurfaceRef;

use super::memory::Memory;
use super::place::Place;
use crate::error::DeviceError;
use crate::frame::{Frame, FrameFormat};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turn {
    #[default]
    Upright,
    Quarter,
    Half,
    ThreeQuarters,
}

impl Turn {
    pub fn is_sideways(self) -> bool {
        matches!(self, Turn::Quarter | Turn::ThreeQuarters)
    }

    pub fn native(self, shown: Place) -> Place {
        let Place { x, y } = shown;
        match self {
            Turn::Upright => shown,
            Turn::Quarter => Place::new(y, 1.0 - x),
            Turn::Half => Place::new(1.0 - x, 1.0 - y),
            Turn::ThreeQuarters => Place::new(1.0 - y, x),
        }
    }

    pub fn shown(self, native: Place) -> Place {
        let back = match self {
            Turn::Quarter => Turn::ThreeQuarters,
            Turn::ThreeQuarters => Turn::Quarter,
            same => same,
        };
        back.native(native)
    }
}

#[cfg(target_os = "macos")]
#[derive(Clone)]
pub struct Surface(pub CFRetained<IOSurfaceRef>);

#[cfg(target_os = "macos")]
unsafe impl Send for Surface {}
#[cfg(target_os = "macos")]
unsafe impl Sync for Surface {}

#[derive(Clone)]
pub enum Pixels {
    #[cfg(target_os = "macos")]
    Bgra(Surface),
    Rgba {
        memory: Arc<Memory>,
        stride: usize,
    },
    Encoded(Arc<Frame>),
}

impl fmt::Debug for Pixels {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            #[cfg(target_os = "macos")]
            Pixels::Bgra(_) => "Bgra",
            Pixels::Rgba { .. } => "Rgba",
            Pixels::Encoded(_) => "Encoded",
        })
    }
}

#[derive(Clone, Debug)]
pub struct Picture {
    pub pixels: Pixels,
    pub size: (u32, u32),
    pub turn: Turn,
    pub held: Turn,
    pub lasts: bool,
    pub number: u64,
    pub taken: Instant,
}

impl Picture {
    #[cfg(target_os = "macos")]
    pub fn surface(surface: Surface) -> Self {
        let side = |pixels: usize| u32::try_from(pixels).unwrap_or(u32::MAX);
        let size = (side(surface.0.width()), side(surface.0.height()));
        Self::of(Pixels::Bgra(surface), size).overwritten()
    }

    pub fn rgba(memory: Arc<Memory>, size: (u32, u32), stride: usize) -> Result<Self, DeviceError> {
        let needed = stride * size.1 as usize;
        if stride < size.0 as usize * 4 || memory.bytes().len() < needed {
            return Err(DeviceError::Parse(format!(
                "a picture of {} by {} does not fit into {} bytes",
                size.0,
                size.1,
                memory.bytes().len()
            )));
        }
        Ok(Self::of(Pixels::Rgba { memory, stride }, size))
    }

    pub fn encoded(frame: Arc<Frame>) -> Result<Self, DeviceError> {
        let format = match frame.format {
            FrameFormat::Jpeg => image::ImageFormat::Jpeg,
            FrameFormat::Png => image::ImageFormat::Png,
        };
        let size = ImageReader::with_format(Cursor::new(&frame.bytes), format)
            .into_dimensions()
            .map_err(|error| DeviceError::Parse(error.to_string()))?;
        Ok(Self::of(Pixels::Encoded(frame), size))
    }

    fn of(pixels: Pixels, size: (u32, u32)) -> Self {
        Self {
            pixels,
            size,
            turn: Turn::Upright,
            held: Turn::Upright,
            lasts: true,
            number: 0,
            taken: Instant::now(),
        }
    }

    pub fn turned(mut self, turn: Turn) -> Self {
        self.turn = turn;
        self.held = turn;
        self
    }

    pub fn already_turned(mut self, held: Turn) -> Self {
        self.held = held;
        self
    }

    pub fn overwritten(mut self) -> Self {
        self.lasts = false;
        self
    }

    pub fn taken_at(mut self, taken: Instant) -> Self {
        self.taken = taken;
        self
    }

    pub fn shown_size(&self) -> (u32, u32) {
        if self.turn.is_sideways() {
            (self.size.1, self.size.0)
        } else {
            self.size
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_on_a_turned_picture_goes_back_to_the_panel() {
        let shown = Place::new(0.25, 0.125);
        assert_eq!(Turn::Upright.native(shown), shown);
        assert_eq!(Turn::Quarter.native(shown), Place::new(0.125, 0.75));
        assert_eq!(Turn::Half.native(shown), Place::new(0.75, 0.875));
        assert_eq!(Turn::ThreeQuarters.native(shown), Place::new(0.875, 0.25));
        for turn in [
            Turn::Upright,
            Turn::Quarter,
            Turn::Half,
            Turn::ThreeQuarters,
        ] {
            assert_eq!(turn.shown(turn.native(shown)), shown);
        }
    }

    #[test]
    fn a_picture_that_does_not_fit_its_memory_is_refused() -> std::io::Result<()> {
        let memory = Arc::new(Memory::blank(4 * 10 * 20)?);
        assert!(Picture::rgba(Arc::clone(&memory), (10, 20), 40).is_ok());
        assert!(Picture::rgba(Arc::clone(&memory), (10, 21), 40).is_err());
        assert!(Picture::rgba(Arc::clone(&memory), (11, 20), 40).is_err());
        let lying = Picture::rgba(memory, (10, 20), 40).map(|kept| kept.turned(Turn::Quarter));
        assert_eq!(lying.ok().map(|kept| kept.shown_size()), Some((20, 10)));
        Ok(())
    }
}
