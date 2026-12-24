use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::Came;

const NAME: &str = "picture";
const SIPS: &str = "/usr/bin/sips";
const UNREADABLE: [(&str, &str, &str); 6] = [
    ("heic", "jpeg", "jpg"),
    ("heif", "jpeg", "jpg"),
    ("avif", "jpeg", "jpg"),
    ("tiff", "png", "png"),
    ("tif", "png", "png"),
    ("bmp", "png", "png"),
];

pub(crate) fn settle(came: Came) -> Option<PathBuf> {
    let file = match came {
        Came::File(file) => file,
        Came::Picture {
            folder,
            kind,
            bytes,
        } => {
            let file = folder.join(NAME).with_extension(kind);
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&file, bytes).ok()?;
            file
        }
        Came::Promised(_) | Came::Nothing => return None,
    };
    let folder = file.parent()?.to_path_buf();
    file.exists()
        .then(|| readable(&file, &folder).unwrap_or(file))
}

fn turns_into(file: &Path) -> Option<(&'static str, &'static str)> {
    let known = file.extension()?.to_string_lossy().to_lowercase();
    let found = UNREADABLE.into_iter().find(|(from, ..)| *from == known);
    found.map(|(_, format, extension)| (format, extension))
}

pub(crate) fn has_to_be_turned(file: &Path) -> bool {
    turns_into(file).is_some()
}

pub(crate) fn turned(file: &Path, folder: &Path) -> PathBuf {
    let made = std::fs::create_dir_all(folder).ok();
    made.and_then(|()| readable(file, folder))
        .unwrap_or_else(|| file.to_path_buf())
}

fn readable(file: &Path, folder: &Path) -> Option<PathBuf> {
    let (format, extension) = turns_into(file)?;
    let turned = folder.join(file.file_name()?).with_extension(extension);
    if turned.exists() {
        return None;
    }
    let done = Command::new(SIPS)
        .args(["-s", "format", format])
        .arg(file)
        .arg("--out")
        .arg(&turned)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    (done && turned.exists()).then_some(turned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot() -> Vec<u8> {
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(8, 4, image::Rgb([200, 40, 40]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        png.into_inner()
    }

    #[test]
    fn bytes_become_a_file_and_other_files_stay_as_they_came() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join("1");
        let came = Came::Picture {
            folder: folder.clone(),
            kind: "png",
            bytes: dot(),
        };
        assert_eq!(settle(came), Some(folder.join("picture.png")));
        let notes = folder.join("notes.pdf");
        std::fs::write(&notes, "pdf").unwrap();
        assert_eq!(settle(Came::File(notes.clone())), Some(notes));
        assert_eq!(settle(Came::File(folder.join("gone.png"))), None);
        assert_eq!(settle(Came::Nothing), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_photo_of_a_phone_becomes_one_that_claude_can_read() {
        let home = tempfile::tempdir().unwrap();
        let (png, heic) = (home.path().join("a.png"), home.path().join("IMG 1.HEIC"));
        std::fs::write(&png, dot()).unwrap();
        let made = Command::new(SIPS)
            .args(["-s", "format", "heic"])
            .arg(&png)
            .arg("--out")
            .arg(&heic)
            .output()
            .unwrap();
        assert!(made.status.success() && heic.exists(), "{made:?}");
        let turned = settle(Came::File(heic)).unwrap();
        assert_eq!(turned, home.path().join("IMG 1.jpg"));
        assert_eq!(image::image_dimensions(turned).unwrap(), (8, 4));
    }
}
