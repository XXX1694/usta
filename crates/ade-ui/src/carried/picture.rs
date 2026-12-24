use std::path::{Path, PathBuf};
use std::process::Command;

use super::Came;
use super::seen::runs;

const NAME: &str = "picture";
const SIPS: &str = "/usr/bin/sips";
const UNNAMEABLE: [char; 3] = ['"', '\n', '\r'];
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

fn cannot_be_named(file: &Path) -> bool {
    file.to_string_lossy().contains(UNNAMEABLE)
}

fn plain_name(file: &Path) -> Option<String> {
    let name = file.file_name()?.to_string_lossy();
    Some(name.replace('"', "'").replace(['\n', '\r'], " "))
}

pub(crate) fn has_to_be_turned(file: &Path) -> bool {
    turns_into(file).is_some() || cannot_be_named(file)
}

pub(crate) fn turned(file: &Path, folder: &Path) -> PathBuf {
    let made = std::fs::create_dir_all(folder).ok();
    made.and_then(|()| readable(file, folder).or_else(|| linked(file, folder)))
        .unwrap_or_else(|| file.to_path_buf())
}

fn linked(file: &Path, folder: &Path) -> Option<PathBuf> {
    if !cannot_be_named(file) {
        return None;
    }
    let link = folder.join(plain_name(file)?);
    #[cfg(unix)]
    std::os::unix::fs::symlink(file, &link).ok()?;
    link.exists().then_some(link)
}

fn readable(file: &Path, folder: &Path) -> Option<PathBuf> {
    let (format, extension) = turns_into(file)?;
    let turned = folder.join(plain_name(file)?).with_extension(extension);
    if turned.exists() {
        return None;
    }
    let mut sips = Command::new(SIPS);
    sips.args(["-s", "format", format])
        .arg(file)
        .arg("--out")
        .arg(&turned);
    let done = runs(sips);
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

    #[test]
    fn a_name_that_cannot_be_written_gets_another_one() {
        let home = tempfile::tempdir().unwrap();
        let odd = home.path().join("my \"best\"\nshot.png");
        std::fs::write(&odd, dot()).unwrap();
        assert!(has_to_be_turned(&odd));
        assert!(!has_to_be_turned(&home.path().join("plain shot.png")));
        let folder = home.path().join("1");
        let named = turned(&odd, &folder);
        assert_eq!(named, folder.join("my 'best' shot.png"));
        assert_eq!(std::fs::read(named).unwrap(), dot());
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
