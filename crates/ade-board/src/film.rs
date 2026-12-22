use std::path::Path;
use std::time::Duration;

use crate::ring::Snap;

const LAST_PICTURE: Duration = Duration::from_millis(400);

#[derive(Debug, thiserror::Error)]
pub enum FilmError {
    #[error("there are no pictures")]
    Empty,
    #[error("this system has no encoder")]
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    NoEncoder,
    #[error("the encoder refused: {0}")]
    Refused(String),
}

pub fn film(snaps: &[Snap], file: &Path) -> Result<(), FilmError> {
    if snaps.is_empty() {
        return Err(FilmError::Empty);
    }
    #[cfg(target_os = "macos")]
    return apple::write(snaps, file);
    #[cfg(not(target_os = "macos"))]
    return Err(FilmError::NoEncoder);
}

#[cfg(target_os = "macos")]
mod apple {
    use std::panic::AssertUnwindSafe;
    use std::path::Path;
    use std::ptr::{self, NonNull};
    use std::thread;
    use std::time::{Duration, Instant};

    use image::RgbImage;
    use objc2::exception::catch;
    use objc2::rc::{Retained, autoreleasepool};
    use objc2::runtime::AnyObject;
    use objc2_av_foundation::{
        AVAssetWriter, AVAssetWriterInput, AVAssetWriterInputPixelBufferAdaptor,
        AVAssetWriterStatus, AVFileTypeMPEG4, AVMediaTypeVideo, AVVideoCodecKey,
        AVVideoCodecTypeH264, AVVideoHeightKey, AVVideoWidthKey,
    };
    use objc2_core_foundation::CFRetained;
    use objc2_core_media::CMTime;
    use objc2_core_video::{
        CVPixelBuffer, CVPixelBufferCreate, CVPixelBufferGetBaseAddress,
        CVPixelBufferGetBytesPerRow, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
        CVPixelBufferUnlockBaseAddress, kCVPixelFormatType_32BGRA,
    };
    use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

    use super::{FilmError, LAST_PICTURE};
    use crate::ring::Snap;

    const MILLISECONDS: i32 = 1000;
    const PATIENCE: Duration = Duration::from_secs(20);
    const GLANCE: Duration = Duration::from_millis(5);

    fn refused(why: impl Into<String>) -> FilmError {
        FilmError::Refused(why.into())
    }

    pub(super) fn write(snaps: &[Snap], file: &Path) -> Result<(), FilmError> {
        let _ = std::fs::remove_file(file);
        let writing = AssertUnwindSafe(|| autoreleasepool(|_| filmed(snaps, file)));
        catch(writing).unwrap_or_else(|thrown| {
            let why = thrown.map(|thrown| thrown.to_string());
            Err(refused(why.unwrap_or_else(|| "it threw".to_owned())))
        })
    }

    fn decoded(snap: &Snap) -> Option<RgbImage> {
        let format = image::ImageFormat::Jpeg;
        let picture = image::load_from_memory_with_format(&snap.jpeg, format).ok()?;
        Some(picture.into_rgb8())
    }

    fn filmed(snaps: &[Snap], file: &Path) -> Result<(), FilmError> {
        let first = snaps.last().and_then(decoded).ok_or(FilmError::Empty)?;
        let (width, height) = (first.width() & !1, first.height() & !1);
        let path = file.to_str().ok_or_else(|| refused("an unusable path"))?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let missing = || refused("a missing constant");
        let (kind, media) = unsafe { (AVFileTypeMPEG4, AVMediaTypeVideo) };
        let (kind, media) = (kind.ok_or_else(missing)?, media.ok_or_else(missing)?);
        let writer = unsafe { AVAssetWriter::assetWriterWithURL_fileType_error(&url, kind) }
            .map_err(|error| refused(error.localizedDescription().to_string()))?;
        let settings = settings(width, height).ok_or_else(missing)?;
        let input = unsafe {
            AVAssetWriterInput::assetWriterInputWithMediaType_outputSettings(media, Some(&settings))
        };
        let adaptor = unsafe {
            AVAssetWriterInputPixelBufferAdaptor::assetWriterInputPixelBufferAdaptorWithAssetWriterInput_sourcePixelBufferAttributes(&input, None)
        };
        unsafe {
            writer.addInput(&input);
            if !writer.startWriting() {
                return Err(problem(&writer));
            }
            writer.startSessionAtSourceTime(CMTime::new(0, MILLISECONDS));
        }
        let begun = snaps[0].at;
        let mut last = -1;
        for snap in snaps {
            let Some(picture) = decoded(snap) else {
                continue;
            };
            let at = i64::try_from(snap.at.duration_since(begun).as_millis()).unwrap_or(i64::MAX);
            let at = at.max(last + 1);
            let buffer = buffer_of(&picture, width, height)?;
            wait_for(&writer, &input)?;
            let time = unsafe { CMTime::new(at, MILLISECONDS) };
            if !unsafe { adaptor.appendPixelBuffer_withPresentationTime(&buffer, time) } {
                return Err(problem(&writer));
            }
            last = at;
        }
        let end = last + LAST_PICTURE.as_millis() as i64;
        unsafe {
            input.markAsFinished();
            writer.endSessionAtSourceTime(CMTime::new(end, MILLISECONDS));
            #[allow(deprecated)]
            let finished = writer.finishWriting();
            if !finished {
                return Err(problem(&writer));
            }
        }
        Ok(())
    }

    fn wait_for(writer: &AVAssetWriter, input: &AVAssetWriterInput) -> Result<(), FilmError> {
        let gives_up = Instant::now() + PATIENCE;
        while !unsafe { input.isReadyForMoreMediaData() } {
            let writes = unsafe { writer.status() } == AVAssetWriterStatus::Writing;
            if !writes || Instant::now() >= gives_up {
                return Err(problem(writer));
            }
            thread::sleep(GLANCE);
        }
        Ok(())
    }

    fn problem(writer: &AVAssetWriter) -> FilmError {
        let error = unsafe { writer.error() };
        refused(error.map_or_else(
            || "it did not say why".to_owned(),
            |error| error.localizedDescription().to_string(),
        ))
    }

    fn settings(width: u32, height: u32) -> Option<Retained<NSDictionary<NSString, AnyObject>>> {
        let (codec, across, down, h264) = unsafe {
            (
                AVVideoCodecKey?,
                AVVideoWidthKey?,
                AVVideoHeightKey?,
                AVVideoCodecTypeH264?,
            )
        };
        let (width, height) = (NSNumber::new_u32(width), NSNumber::new_u32(height));
        let values: [&AnyObject; 3] = [h264, &width, &height];
        Some(NSDictionary::from_slices(&[codec, across, down], &values))
    }

    fn buffer_of(
        picture: &RgbImage,
        width: u32,
        height: u32,
    ) -> Result<CFRetained<CVPixelBuffer>, FilmError> {
        let fitted;
        let picture = if picture.dimensions() == (width, height) {
            picture
        } else {
            fitted = in_the_middle(picture, width, height);
            &fitted
        };
        let mut made: *mut CVPixelBuffer = ptr::null_mut();
        let status = unsafe {
            CVPixelBufferCreate(
                None,
                width as usize,
                height as usize,
                kCVPixelFormatType_32BGRA,
                None,
                NonNull::from(&mut made),
            )
        };
        let made = NonNull::new(made).filter(|_| status == 0);
        let made = made.ok_or_else(|| refused(format!("no buffer, {status}")))?;
        let buffer = unsafe { CFRetained::from_raw(made) };
        let flags = CVPixelBufferLockFlags(0);
        if unsafe { CVPixelBufferLockBaseAddress(&buffer, flags) } != 0 {
            return Err(refused("the buffer would not lock"));
        }
        let start = CVPixelBufferGetBaseAddress(&buffer).cast::<u8>();
        let stride = CVPixelBufferGetBytesPerRow(&buffer);
        for (y, row) in picture.rows().enumerate() {
            let line = unsafe {
                std::slice::from_raw_parts_mut(start.add(y * stride), width as usize * 4)
            };
            for (dot, pixel) in line.as_chunks_mut::<4>().0.iter_mut().zip(row) {
                let [red, green, blue] = pixel.0;
                *dot = [blue, green, red, 255];
            }
        }
        unsafe { CVPixelBufferUnlockBaseAddress(&buffer, flags) };
        Ok(buffer)
    }

    fn in_the_middle(picture: &RgbImage, width: u32, height: u32) -> RgbImage {
        let across = f64::from(width) / f64::from(picture.width());
        let down = f64::from(height) / f64::from(picture.height());
        let scale = across.min(down);
        let side = |side: u32| ((f64::from(side) * scale) as u32).max(1);
        let (across, down) = (side(picture.width()), side(picture.height()));
        let filter = image::imageops::FilterType::Triangle;
        let small = image::imageops::resize(picture, across, down, filter);
        let mut whole = RgbImage::new(width, height);
        let (left, top) = (
            (width - across.min(width)) / 2,
            (height - down.min(height)) / 2,
        );
        image::imageops::overlay(&mut whole, &small, left.into(), top.into());
        whole
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::io::Cursor;
    use std::time::Instant;

    use super::*;

    fn snap(at: Instant, size: (u32, u32), shade: u8) -> Snap {
        let picture = image::RgbImage::from_pixel(size.0, size.1, image::Rgb([shade, 90, 200]));
        let mut jpeg = Cursor::new(Vec::new());
        let written = picture.write_to(&mut jpeg, image::ImageFormat::Jpeg);
        assert!(written.is_ok());
        Snap {
            at,
            jpeg: jpeg.into_inner(),
        }
    }

    #[test]
    fn the_last_seconds_become_a_film_with_the_systems_own_encoder() -> Result<(), FilmError> {
        let folder = tempfile::tempdir().map_err(|error| FilmError::Refused(error.to_string()))?;
        let file = folder.path().join("lane.mp4");
        let begun = Instant::now();
        let mut snaps: Vec<Snap> = (0..20)
            .map(|at| {
                snap(
                    begun + Duration::from_millis(125 * at),
                    (287, 640),
                    at as u8 * 12,
                )
            })
            .collect();
        snaps.push(snap(begun + Duration::from_secs(3), (640, 287), 7));
        film(&snaps, &file)?;
        let bytes = std::fs::read(&file).unwrap_or_default();
        let has = |mark: &[u8]| bytes.windows(4).any(|part| part == mark);
        assert!(has(b"ftyp") && has(b"moov") && has(b"avc1"));
        assert!(matches!(film(&[], &file), Err(FilmError::Empty)));
        Ok(())
    }

    #[test]
    fn a_folder_that_is_not_there_is_an_error_and_not_a_crash() {
        let snaps = [snap(Instant::now(), (64, 64), 1)];
        let nowhere = std::path::Path::new("/nowhere/at/all/lane.mp4");
        assert!(matches!(film(&snaps, nowhere), Err(FilmError::Refused(_))));
    }
}
