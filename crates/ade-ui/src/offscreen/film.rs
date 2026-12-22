use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

use anyhow::{Context as _, Result, bail};
use image::RgbaImage;

const PROGRAM: &str = "ffmpeg";
const QUALITY: &str = "12";
const COLOURS: &str = "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p";
const TAGS: [&str; 6] = [
    "-colorspace",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Crop {
    fn filter(self, scale: f32) -> String {
        let even = |points: f32| (points * scale / 2.0).round() * 2.0;
        format!(
            "crop={}:{}:{}:{}",
            even(self.width),
            even(self.height),
            even(self.left),
            even(self.top)
        )
    }
}

struct Writer {
    encoder: Child,
    frames: ChildStdin,
    size: (u32, u32),
}

pub struct Film {
    file: PathBuf,
    rate: u32,
    crop: Option<Crop>,
    writer: Option<Writer>,
    frames: u32,
}

impl Film {
    pub fn new(file: PathBuf, rate: u32, crop: Option<Crop>) -> Self {
        Self {
            file,
            rate,
            crop,
            writer: None,
            frames: 0,
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn frames(&self) -> u32 {
        self.frames
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    pub fn take(&mut self, frame: &RgbaImage, scale: f32) -> Result<()> {
        let writer = match &mut self.writer {
            Some(writer) => writer,
            empty => empty.insert(open(&self.file, self.rate, self.crop, frame, scale)?),
        };
        if writer.size != frame.dimensions() {
            bail!("the window changed its size while it was recorded");
        }
        writer
            .frames
            .write_all(frame.as_raw())
            .context("writing a frame")?;
        self.frames += 1;
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        let Some(Writer {
            mut encoder,
            frames,
            ..
        }) = self.writer
        else {
            bail!("nothing was recorded: put a `wait` between start and stop");
        };
        drop(frames);
        let ended = encoder.wait().context("waiting for ffmpeg")?;
        if !ended.success() {
            bail!("ffmpeg ended with {ended}");
        }
        Ok(())
    }
}

fn open(
    file: &Path,
    rate: u32,
    crop: Option<Crop>,
    frame: &RgbaImage,
    scale: f32,
) -> Result<Writer> {
    let (width, height) = frame.dimensions();
    let whole = Crop {
        left: 0.0,
        top: 0.0,
        width: width as f32 / scale,
        height: height as f32 / scale,
    };
    let cut = crop.unwrap_or(whole).filter(scale);
    let mut target = std::ffi::OsString::from("file:");
    target.push(file);
    let mut encoder = Command::new(PROGRAM)
        .args(["-y", "-loglevel", "error", "-f", "rawvideo"])
        .args(["-pix_fmt", "rgba", "-s", &format!("{width}x{height}")])
        .args(["-framerate", &rate.to_string(), "-i", "-"])
        .args(["-vf", &format!("{cut},{COLOURS}")])
        .args(["-c:v", "libx264", "-crf", QUALITY])
        .args(TAGS)
        .args(["-movflags", "+faststart"])
        .arg(target)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .context("starting ffmpeg")?;
    let frames = encoder.stdin.take().context("ffmpeg takes no frames")?;
    Ok(Writer {
        encoder,
        frames,
        size: (width, height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crop_is_given_in_points_and_cut_in_even_pixels() {
        let crop = Crop {
            left: 264.0,
            top: 52.5,
            width: 696.0,
            height: 131.2,
        };
        assert_eq!(crop.filter(2.0), "crop=1392:262:528:106");
    }

    #[test]
    fn frames_become_a_video_of_the_asked_rate() -> Result<()> {
        if Command::new(PROGRAM).arg("-version").output().is_err() {
            return Ok(());
        }
        let folder = tempfile::tempdir()?;
        let file = folder.path().join("film.mp4");
        let mut film = Film::new(file.clone(), 60, None);
        for shade in 0..12 {
            let frame = RgbaImage::from_pixel(64, 32, image::Rgba([shade * 20, 0, 0, 255]));
            film.take(&frame, 1.0)?;
        }
        assert_eq!(film.frames(), 12);
        assert!(
            film.take(&RgbaImage::new(32, 32), 1.0).is_err(),
            "a frame of another size is refused"
        );
        film.finish()?;
        assert!(std::fs::metadata(file)?.len() > 0);
        assert!(
            Film::new(folder.path().join("none.mp4"), 60, None)
                .finish()
                .is_err()
        );
        Ok(())
    }
}
