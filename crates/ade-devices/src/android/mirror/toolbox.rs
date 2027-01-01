use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::{self, NonNull};

use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_io_surface::IOSurfaceRef;

use super::annex::{Settings, with_lengths};
use super::{Decoder, Unreadable};
use crate::live::{Picture, Surface};

const BGRA: i32 = 0x4247_5241;
const LENGTH_OF_A_LENGTH: i32 = 4;
const MEMORY_AT_ONCE: u32 = 1;
const ONE_PICTURE: isize = 1;
const KEPT: usize = 3;

type Code = i32;
type Made = *mut *const CFType;

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
struct Moment {
    value: i64,
    scale: i32,
    flags: u32,
    epoch: i64,
}

type Handed =
    unsafe extern "C-unwind" fn(*mut c_void, *mut c_void, Code, u32, *const CFType, Moment, Moment);

#[repr(C)]
struct HandedTo {
    hands: Handed,
    whom: *mut c_void,
}

#[link(name = "CoreMedia", kind = "framework")]
unsafe extern "C-unwind" {
    fn CMVideoFormatDescriptionCreateFromH264ParameterSets(
        allocator: *const c_void,
        count: usize,
        sets: *const *const u8,
        sizes: *const usize,
        length_of_a_length: i32,
        made: Made,
    ) -> Code;
    fn CMBlockBufferCreateWithMemoryBlock(
        allocator: *const c_void,
        memory: *mut c_void,
        length: usize,
        allocator_of_memory: *const c_void,
        source: *const c_void,
        from: usize,
        used: usize,
        flags: u32,
        made: Made,
    ) -> Code;
    fn CMBlockBufferReplaceDataBytes(
        bytes: *const c_void,
        buffer: &CFType,
        from: usize,
        length: usize,
    ) -> Code;
    fn CMSampleBufferCreateReady(
        allocator: *const c_void,
        data: &CFType,
        format: &CFType,
        samples: isize,
        timings: isize,
        timing: *const c_void,
        sizes: isize,
        size: *const usize,
        made: Made,
    ) -> Code;
}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C-unwind" {
    static kCVPixelBufferPixelFormatTypeKey: &'static CFString;
    static kCVPixelBufferIOSurfacePropertiesKey: &'static CFString;
    static kCVPixelBufferMetalCompatibilityKey: &'static CFString;
    fn CVPixelBufferGetIOSurface(buffer: &CFType) -> Option<NonNull<IOSurfaceRef>>;
    fn CVPixelBufferGetWidth(buffer: &CFType) -> usize;
    fn CVPixelBufferGetHeight(buffer: &CFType) -> usize;
}

#[link(name = "VideoToolbox", kind = "framework")]
unsafe extern "C-unwind" {
    fn VTDecompressionSessionCreate(
        allocator: *const c_void,
        format: &CFType,
        decoder: *const c_void,
        pictures: &CFDictionary,
        to: *const HandedTo,
        made: Made,
    ) -> Code;
    fn VTDecompressionSessionDecodeFrame(
        session: &CFType,
        sample: &CFType,
        flags: u32,
        frame: *mut c_void,
        told: *mut u32,
    ) -> Code;
    fn VTDecompressionSessionInvalidate(session: &CFType);
}

struct Session {
    format: CFRetained<CFType>,
    decodes: CFRetained<CFType>,
}

#[derive(Default)]
struct Slot {
    code: Code,
    picture: Option<CFRetained<CFType>>,
}

#[derive(Default)]
pub(super) struct Toolbox {
    settings: Option<Settings>,
    session: Option<Session>,
    recent: VecDeque<CFRetained<CFType>>,
}

fn made(
    what: &'static str,
    make: impl FnOnce(Made) -> Code,
) -> Result<CFRetained<CFType>, Unreadable> {
    let mut made = ptr::null();
    let code = make(&mut made);
    let whole = NonNull::new(made.cast_mut()).filter(|_| code == 0);
    whole
        .map(|made| unsafe { CFRetained::from_raw(made) })
        .ok_or(Unreadable { what, code })
}

fn is_done(what: &'static str, code: Code) -> Result<(), Unreadable> {
    match code {
        0 => Ok(()),
        code => Err(Unreadable { what, code }),
    }
}

unsafe extern "C-unwind" fn takes(
    _: *mut c_void,
    slot: *mut c_void,
    code: Code,
    _: u32,
    picture: *const CFType,
    _: Moment,
    _: Moment,
) {
    let Some(slot) = (unsafe { slot.cast::<Slot>().as_mut() }) else {
        return;
    };
    slot.code = code;
    slot.picture =
        NonNull::new(picture.cast_mut()).map(|picture| unsafe { CFRetained::retain(picture) });
}

fn as_the_window_wants_them() -> CFRetained<CFDictionary<CFString, CFType>> {
    let format = CFNumber::new_i32(BGRA);
    let on_a_surface = CFDictionary::<CFString, CFType>::empty();
    let keys: [&CFString; 3] = unsafe {
        [
            kCVPixelBufferPixelFormatTypeKey,
            kCVPixelBufferIOSurfacePropertiesKey,
            kCVPixelBufferMetalCompatibilityKey,
        ]
    };
    let values: [&CFType; 3] = [&format, on_a_surface.as_opaque(), CFBoolean::new(true)];
    CFDictionary::from_slices(&keys, &values)
}

impl Session {
    fn of(settings: &Settings) -> Result<Self, Unreadable> {
        let sets = [settings.sequence.as_ptr(), settings.picture.as_ptr()];
        let sizes = [settings.sequence.len(), settings.picture.len()];
        let format = made("the settings of a video", |made| unsafe {
            CMVideoFormatDescriptionCreateFromH264ParameterSets(
                ptr::null(),
                sets.len(),
                sets.as_ptr(),
                sizes.as_ptr(),
                LENGTH_OF_A_LENGTH,
                made,
            )
        })?;
        let pictures = as_the_window_wants_them();
        let to = HandedTo {
            hands: takes,
            whom: ptr::null_mut(),
        };
        let decodes = made("a decoder", |made| unsafe {
            VTDecompressionSessionCreate(
                ptr::null(),
                &format,
                ptr::null(),
                pictures.as_opaque(),
                &to,
                made,
            )
        })?;
        Ok(Self { format, decodes })
    }

    fn sample(&self, bytes: &[u8]) -> Result<CFRetained<CFType>, Unreadable> {
        let length = bytes.len();
        let block = made("memory for a picture", |made| unsafe {
            CMBlockBufferCreateWithMemoryBlock(
                ptr::null(),
                ptr::null_mut(),
                length,
                ptr::null(),
                ptr::null(),
                0,
                length,
                MEMORY_AT_ONCE,
                made,
            )
        })?;
        is_done("the bytes of a picture", unsafe {
            CMBlockBufferReplaceDataBytes(bytes.as_ptr().cast(), &block, 0, length)
        })?;
        made("a picture to decode", |made| unsafe {
            CMSampleBufferCreateReady(
                ptr::null(),
                &block,
                &self.format,
                ONE_PICTURE,
                0,
                ptr::null(),
                ONE_PICTURE,
                &length,
                made,
            )
        })
    }

    fn decoded(&self, bytes: &[u8]) -> Result<Option<CFRetained<CFType>>, Unreadable> {
        let sample = self.sample(bytes)?;
        let mut slot = Slot::default();
        is_done("a picture", unsafe {
            VTDecompressionSessionDecodeFrame(
                &self.decodes,
                &sample,
                0,
                (&raw mut slot).cast(),
                ptr::null_mut(),
            )
        })?;
        is_done("a picture of the video", slot.code)?;
        Ok(slot.picture)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe { VTDecompressionSessionInvalidate(&self.decodes) };
    }
}

impl Decoder for Toolbox {
    fn settings(&mut self, bytes: &[u8]) -> Result<(), Unreadable> {
        let settings = Settings::among(bytes);
        if settings.is_none() || settings == self.settings {
            return Ok(());
        }
        self.session = settings.as_ref().map(Session::of).transpose()?;
        self.settings = settings;
        Ok(())
    }

    fn picture(&mut self, bytes: &[u8]) -> Result<Option<Picture>, Unreadable> {
        let packed = with_lengths(bytes);
        let Some(session) = self.session.as_ref().filter(|_| !packed.is_empty()) else {
            return Ok(None);
        };
        let Some(buffer) = session.decoded(&packed)? else {
            return Ok(None);
        };
        let side = |pixels: usize| u32::try_from(pixels).unwrap_or(u32::MAX);
        let (surface, size) = unsafe {
            let surface = CVPixelBufferGetIOSurface(&buffer);
            let size = (
                side(CVPixelBufferGetWidth(&buffer)),
                side(CVPixelBufferGetHeight(&buffer)),
            );
            (surface.map(|surface| CFRetained::retain(surface)), size)
        };
        self.recent.push_back(buffer);
        if self.recent.len() > KEPT {
            self.recent.pop_front();
        }
        Ok(surface.map(|surface| Picture {
            size,
            ..Picture::surface(Surface(surface))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::stream::{TWO_COLOURS, recorded};
    use super::*;
    use crate::live::Cut;

    const SIZE: (u32, u32) = (176, 320);

    fn colour(picture: &Picture) -> Option<[u8; 3]> {
        let middle = Cut {
            left: 80,
            top: 160,
            right: 81,
            bottom: 161,
        };
        picture.cut(middle).map(|cut| cut.get_pixel(0, 0).0)
    }

    #[test]
    fn a_recorded_video_becomes_the_pictures_it_was_made_of() -> Result<(), Unreadable> {
        let (settings, pictures) = recorded(TWO_COLOURS);
        let mut toolbox = Toolbox::default();
        assert!(toolbox.picture(&pictures[0])?.is_none(), "no settings yet");
        toolbox.settings(&settings)?;
        let mut shown = Vec::new();
        for picture in &pictures {
            let decoded = toolbox.picture(picture)?;
            let decoded = decoded.ok_or(Unreadable {
                what: "nothing came",
                code: 0,
            })?;
            assert_eq!(decoded.size, SIZE);
            shown.extend(colour(&decoded));
        }
        assert_eq!(shown.len(), pictures.len());
        let [red, _, blue] = shown[0];
        assert!(red > 200 && blue < 60, "red at first: {shown:?}");
        let [red, _, blue] = shown[shown.len() - 1];
        assert!(blue > 200 && red < 60, "blue at last: {shown:?}");
        Ok(())
    }

    #[test]
    fn settings_that_are_none_are_refused_with_a_code() {
        let mut toolbox = Toolbox::default();
        let broken = [0, 0, 1, 0x67, 1, 0, 0, 1, 0x68, 1];
        assert!(toolbox.settings(&broken).is_err());
        assert!(toolbox.settings(b"nothing").is_ok());
    }
}
