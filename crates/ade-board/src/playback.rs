use std::path::Path;
use std::time::Duration;

use crate::film::FilmError;

#[derive(Clone, Debug, PartialEq)]
pub struct Still {
    pub at: Duration,
    pub size: (u32, u32),
    pub bgra: Vec<u8>,
}

pub fn playback(film: &Path) -> Result<Vec<Still>, FilmError> {
    #[cfg(target_os = "macos")]
    return apple::read(film);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = film;
        Err(FilmError::NoEncoder)
    }
}

#[cfg(target_os = "macos")]
mod apple {
    use std::panic::AssertUnwindSafe;
    use std::path::Path;
    use std::time::Duration;

    use objc2::exception::catch;
    use objc2::rc::autoreleasepool;
    use objc2::runtime::AnyObject;
    use objc2_av_foundation::{
        AVAssetReader, AVAssetReaderTrackOutput, AVMediaTypeVideo, AVURLAsset,
    };
    use objc2_core_foundation::CFString;
    use objc2_core_video::{
        CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
        CVPixelBufferGetHeight, CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress,
        CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress, kCVPixelBufferPixelFormatTypeKey,
        kCVPixelFormatType_32BGRA,
    };
    use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

    use super::Still;
    use crate::film::FilmError;

    const MOST: usize = 240;
    const LARGEST: usize = 4_096;

    fn refused(why: impl Into<String>) -> FilmError {
        FilmError::Refused(why.into())
    }

    pub(super) fn read(film: &Path) -> Result<Vec<Still>, FilmError> {
        let reading = AssertUnwindSafe(|| autoreleasepool(|_| stills(film)));
        catch(reading).unwrap_or_else(|thrown| {
            let why = thrown.map(|thrown| thrown.to_string());
            Err(refused(why.unwrap_or_else(|| "it threw".to_owned())))
        })
    }

    fn stills(film: &Path) -> Result<Vec<Still>, FilmError> {
        let path = film.to_str().ok_or_else(|| refused("an unusable path"))?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let missing = || refused("a missing constant");
        let media = unsafe { AVMediaTypeVideo }.ok_or_else(missing)?;
        let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&url, None) };
        #[allow(deprecated)]
        let tracks = unsafe { asset.tracksWithMediaType(media) };
        let track = tracks.firstObject().ok_or(FilmError::Empty)?;
        let reader = unsafe { AVAssetReader::assetReaderWithAsset_error(&asset) }
            .map_err(|error| refused(error.localizedDescription().to_string()))?;
        let format = NSNumber::new_u32(kCVPixelFormatType_32BGRA);
        let key: &CFString = unsafe { kCVPixelBufferPixelFormatTypeKey };
        let key = NSString::from_str(&key.to_string());
        let value: &AnyObject = &format;
        let settings = NSDictionary::from_slices(&[&*key], &[value]);
        let output = unsafe {
            AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(
                &track,
                Some(&settings),
            )
        };
        unsafe { reader.addOutput(&output) };
        if !unsafe { reader.startReading() } {
            return Err(refused("the film would not open"));
        }
        let mut read = Vec::new();
        while read.len() < MOST
            && let Some(sample) = unsafe { output.copyNextSampleBuffer() }
        {
            let at = unsafe { sample.presentation_time_stamp().seconds() };
            let Some(picture) = (unsafe { sample.image_buffer() }) else {
                continue;
            };
            let (size, bgra) = pixels(&picture)?;
            read.push(Still {
                at: Duration::try_from_secs_f64(at).unwrap_or_default(),
                size,
                bgra,
            });
        }
        unsafe { reader.cancelReading() };
        if read.is_empty() {
            return Err(FilmError::Empty);
        }
        Ok(read)
    }

    fn pixels(picture: &CVPixelBuffer) -> Result<((u32, u32), Vec<u8>), FilmError> {
        let only_reads = CVPixelBufferLockFlags::ReadOnly;
        if unsafe { CVPixelBufferLockBaseAddress(picture, only_reads) } != 0 {
            return Err(refused("a picture would not lock"));
        }
        let (width, height) = (
            CVPixelBufferGetWidth(picture),
            CVPixelBufferGetHeight(picture),
        );
        let stride = CVPixelBufferGetBytesPerRow(picture);
        let start = CVPixelBufferGetBaseAddress(picture)
            .cast::<u8>()
            .cast_const();
        let fits = !start.is_null()
            && (1..=LARGEST).contains(&width)
            && (1..=LARGEST).contains(&height)
            && stride >= width * 4;
        let mut bgra = Vec::new();
        if fits {
            bgra.reserve_exact(width * height * 4);
            for y in 0..height {
                let row = unsafe { std::slice::from_raw_parts(start.add(y * stride), width * 4) };
                bgra.extend_from_slice(row);
            }
        }
        unsafe { CVPixelBufferUnlockBaseAddress(picture, only_reads) };
        if fits {
            Ok(((width as u32, height as u32), bgra))
        } else {
            Err(refused("a picture has an odd shape"))
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::io::Cursor;
    use std::time::Instant;

    use super::*;
    use crate::film::film;
    use crate::ring::Snap;

    #[test]
    fn a_film_gives_its_pictures_back_in_order() -> Result<(), FilmError> {
        let refused = |error: std::io::Error| FilmError::Refused(error.to_string());
        let folder = tempfile::tempdir().map_err(refused)?;
        let file = folder.path().join("lane.mp4");
        let begun = Instant::now();
        let snaps: Vec<Snap> = (0..8_u8)
            .map(|at| {
                let shade = image::Rgb([20 + at * 28, 90, 200]);
                let mut jpeg = Cursor::new(Vec::new());
                let picture = image::RgbImage::from_pixel(288, 640, shade);
                assert!(
                    picture
                        .write_to(&mut jpeg, image::ImageFormat::Jpeg)
                        .is_ok()
                );
                Snap {
                    at: begun + Duration::from_millis(125 * u64::from(at)),
                    jpeg: jpeg.into_inner(),
                }
            })
            .collect();
        film(&snaps, &file)?;
        let stills = playback(&file)?;
        assert_eq!(stills.len(), 8);
        assert!(stills.iter().all(|still| still.size == (288, 640)));
        assert!(stills.is_sorted_by_key(|still| still.at));
        let red = |still: &Still| still.bgra[2];
        assert!(red(&stills[0]) < 50 && red(&stills[7]) > 180);
        Ok(())
    }

    #[test]
    fn what_is_no_film_is_an_error_and_not_a_crash() -> std::io::Result<()> {
        let folder = tempfile::tempdir()?;
        let file = folder.path().join("lane.mp4");
        assert!(playback(&file).is_err());
        std::fs::write(&file, "words, not a film")?;
        assert!(playback(&file).is_err());
        Ok(())
    }
}
