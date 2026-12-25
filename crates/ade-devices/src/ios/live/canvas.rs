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
    use std::ffi::c_void;
    use std::ptr;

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

    #[link(name = "CoreVideo", kind = "framework")]
    unsafe extern "C" {
        fn CVPixelBufferCreateWithIOSurface(
            allocator: *const c_void,
            surface: &IOSurfaceRef,
            attributes: *const c_void,
            made: *mut *const c_void,
        ) -> i32;
        fn CVPixelBufferGetDataSize(buffer: *const c_void) -> usize;
        fn CVPixelBufferRelease(buffer: *const c_void);
    }

    fn written_by_axe(canvas: &Canvas) -> usize {
        let mut buffer = ptr::null();
        let surface = &canvas.surface;
        unsafe {
            let failed =
                CVPixelBufferCreateWithIOSurface(ptr::null(), surface, ptr::null(), &mut buffer);
            assert_eq!(failed, 0);
            let size = CVPixelBufferGetDataSize(buffer);
            CVPixelBufferRelease(buffer);
            size
        }
    }

    #[test]
    fn a_canvas_is_as_long_as_the_frames_that_axe_writes_on_this_mac() -> Result<(), Fault> {
        for size in [(1206, 2622), (1320, 2868), (2064, 2752), (750, 1334)] {
            let canvas = Canvas::blank(size)?;
            let rows = canvas.share().bytes_per_row() * size.1 as usize;
            assert!(rows >= (size.0 * size.1 * 4) as usize, "{size:?}");
            assert!(canvas.bytes() >= rows, "{size:?}");
            assert_eq!(canvas.bytes(), written_by_axe(&canvas), "{size:?}");
        }
        Ok(())
    }
}
