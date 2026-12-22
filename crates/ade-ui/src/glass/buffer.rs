use std::ptr::NonNull;

use anyhow::{Context as _, Result, ensure};
use gpui_kit::{Bounds, Pixels, Window};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetPixelFormatType, CVPixelBufferPool, kCVPixelBufferHeightKey,
    kCVPixelBufferIOSurfacePropertiesKey, kCVPixelBufferMetalCompatibilityKey,
    kCVPixelBufferPixelFormatTypeKey, kCVPixelBufferPoolAllocationThresholdKey,
    kCVPixelBufferWidthKey, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
};

const PAINTABLE: u32 = kCVPixelFormatType_420YpCbCr8BiPlanarFullRange;
const MOST: i32 = 6;

#[derive(Clone)]
pub(super) struct Buffer(CFRetained<CVPixelBuffer>);

unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}

impl Buffer {
    fn checked(raw: CFRetained<CVPixelBuffer>) -> Option<Self> {
        (CVPixelBufferGetPixelFormatType(&raw) == PAINTABLE).then_some(Self(raw))
    }

    pub(super) fn raw(&self) -> &CVPixelBuffer {
        &self.0
    }

    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        window.paint_surface(bounds, self.0.clone());
    }
}

pub(super) struct Pool(CFRetained<CVPixelBufferPool>);

impl Pool {
    pub(super) fn of(width: usize, height: usize) -> Result<Self> {
        let number = |value: usize| -> Result<CFRetained<CFNumber>> {
            Ok(CFNumber::new_i32(i32::try_from(value)?))
        };
        let empty = CFDictionary::<CFString, CFType>::empty();
        let yes = CFBoolean::new(true);
        let format = CFNumber::new_i32(PAINTABLE.cast_signed());
        let (width, height) = (number(width)?, number(height)?);
        let keys: [&CFString; 5] = unsafe {
            [
                kCVPixelBufferIOSurfacePropertiesKey,
                kCVPixelBufferMetalCompatibilityKey,
                kCVPixelBufferPixelFormatTypeKey,
                kCVPixelBufferWidthKey,
                kCVPixelBufferHeightKey,
            ]
        };
        let values: [&CFType; 5] = [
            empty.as_ref(),
            yes.as_ref(),
            format.as_ref(),
            width.as_ref(),
            height.as_ref(),
        ];
        let attributes = CFDictionary::<CFString, CFType>::from_slices(&keys, &values);
        let mut made = std::ptr::null_mut();
        let status = unsafe {
            CVPixelBufferPool::create(
                None,
                None,
                Some(attributes.as_opaque()),
                NonNull::from(&mut made),
            )
        };
        ensure!(status == 0, "no pool of pictures, CoreVideo says {status}");
        let made = NonNull::new(made).context("CoreVideo made no pool")?;
        Ok(Self(unsafe { CFRetained::from_raw(made) }))
    }

    pub(super) fn take(&self) -> Option<Buffer> {
        let most = CFNumber::new_i32(MOST);
        let limit = CFDictionary::<CFString, CFType>::from_slices(
            &[unsafe { kCVPixelBufferPoolAllocationThresholdKey }],
            &[most.as_ref()],
        );
        let mut made = std::ptr::null_mut();
        let status = unsafe {
            CVPixelBufferPool::create_pixel_buffer_with_aux_attributes(
                None,
                &self.0,
                Some(limit.as_opaque()),
                NonNull::from(&mut made),
            )
        };
        let made = NonNull::new(made).filter(|_| status == 0)?;
        Buffer::checked(unsafe { CFRetained::from_raw(made) })
    }
}
