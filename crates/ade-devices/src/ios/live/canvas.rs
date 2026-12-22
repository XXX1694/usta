use std::ptr::NonNull;
use std::slice;

use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_io_surface::{
    IOSurfaceLockOptions, IOSurfaceRef, kIOSurfaceBytesPerElement, kIOSurfaceHeight,
    kIOSurfacePixelFormat, kIOSurfaceWidth,
};

use super::fault::Fault;

pub(super) const BGRA: u32 = 0x4247_5241;
const BYTES_PER_PIXEL: i32 = 4;

pub(super) struct Canvas {
    surface: CFRetained<IOSurfaceRef>,
}

unsafe impl Send for Canvas {}

impl Canvas {
    pub(super) fn blank(size: (u32, u32)) -> Result<Self, Fault> {
        let number = |value: i32| CFNumber::new_i32(value);
        let (width, height) = (number(size.0 as i32), number(size.1 as i32));
        let (bytes, format) = (number(BYTES_PER_PIXEL), number(BGRA as i32));
        let keys: [&CFString; 4] = unsafe {
            [
                kIOSurfaceWidth,
                kIOSurfaceHeight,
                kIOSurfaceBytesPerElement,
                kIOSurfacePixelFormat,
            ]
        };
        let values: [&CFType; 4] = [&width, &height, &bytes, &format];
        let wanted = CFDictionary::from_slices(&keys, &values);
        let surface = unsafe { IOSurfaceRef::new(wanted.as_opaque()) };
        surface
            .map(|surface| Self { surface })
            .ok_or_else(|| Fault::Broken(format!("no surface of {} by {}", size.0, size.1)))
    }

    pub(super) fn share(&self) -> CFRetained<IOSurfaceRef> {
        self.surface.clone()
    }

    pub(super) fn bytes(&self) -> usize {
        self.surface.alloc_size()
    }

    pub(super) fn paint<T>(&mut self, act: impl FnOnce(&mut [u8]) -> T) -> T {
        let locked = Locked::over(&self.surface, IOSurfaceLockOptions::empty());
        act(unsafe { slice::from_raw_parts_mut(locked.start.as_ptr(), self.bytes()) })
    }

    pub(super) fn is_like(&self, other: &Canvas) -> bool {
        let options = IOSurfaceLockOptions::ReadOnly;
        let (own, others) = (
            Locked::over(&self.surface, options),
            Locked::over(&other.surface, options),
        );
        own.bytes() == others.bytes()
    }
}

struct Locked<'a> {
    surface: &'a IOSurfaceRef,
    options: IOSurfaceLockOptions,
    start: NonNull<u8>,
}

impl<'a> Locked<'a> {
    fn over(surface: &'a IOSurfaceRef, options: IOSurfaceLockOptions) -> Self {
        unsafe { surface.lock(options, std::ptr::null_mut()) };
        Self {
            surface,
            options,
            start: surface.base_address().cast(),
        }
    }

    fn bytes(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.start.as_ptr(), self.surface.alloc_size()) }
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        unsafe { self.surface.unlock(self.options, std::ptr::null_mut()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_canvas_is_painted_and_compared() -> Result<(), Fault> {
        let (mut first, mut second) = (Canvas::blank((8, 8))?, Canvas::blank((8, 8))?);
        first.paint(|bytes| bytes.fill(3));
        second.paint(|bytes| bytes.fill(3));
        assert!(first.is_like(&second));
        second.paint(|bytes| bytes[5] = 4);
        assert!(!first.is_like(&second));
        assert_eq!(first.share().pixel_format(), BGRA);
        assert!(first.bytes() >= 8 * 8 * 4);
        Ok(())
    }

    #[test]
    fn a_canvas_is_laid_out_like_the_frames_that_axe_writes() -> Result<(), Fault> {
        let canvas = Canvas::blank((1206, 2622))?;
        assert_eq!(canvas.share().bytes_per_row(), 4864);
        assert_eq!(canvas.bytes(), 12_763_136);
        Ok(())
    }
}
