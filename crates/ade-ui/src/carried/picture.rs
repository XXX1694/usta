use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ade_core::disk;

use super::Came;
use super::aside::{Board, Guard, fetch, fetch_guarded};
use super::seen::runs;

pub(super) const NAME: &str = "picture";
pub(super) const DRAFT: &str = ".picture-half";
const MOST_ALIKE: usize = 1_000;
const PATIENCE: Duration = Duration::from_secs(60);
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failed {
    NotCome,
    Silent,
    Forbidden,
    NotReadable,
}

pub(super) fn keep(folder: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let (draft, file) = (folder.join(DRAFT), folder.join(name));
    disk::create_own_folder(folder)?;
    disk::create_own_file(&draft)?;
    std::fs::write(&draft, bytes)?;
    std::fs::rename(&draft, &file)?;
    Ok(file)
}

pub(super) fn leave_no_draft(folder: &Path) {
    std::fs::remove_file(folder.join(DRAFT)).ok();
}

pub(crate) fn settle(came: Came) -> Result<PathBuf, Failed> {
    settle_by(came, fetch)
}

pub(crate) fn settle_guarded(came: Came, guard: &Guard) -> Result<PathBuf, Failed> {
    settle_by(came, |board| fetch_guarded(board, guard))
}

fn settle_by(
    came: Came,
    fetch: impl Fn(&Board) -> Result<PathBuf, Failed>,
) -> Result<PathBuf, Failed> {
    let file = match came {
        Came::File(file) => file,
        Came::Picture {
            folder,
            kind,
            bytes,
        } => {
            let name = format!("{NAME}.{kind}");
            keep(&folder, &name, &bytes).map_err(|_| Failed::NotCome)?
        }
        Came::OnBoard(board) => fetch(&board)?,
        Came::Promised(_) | Came::Nothing => return Err(Failed::NotCome),
    };
    let folder = file.parent().ok_or(Failed::NotCome)?;
    match file.exists() {
        true => turned(&file, folder),
        false => Err(Failed::NotCome),
    }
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

pub(crate) fn turned(file: &Path, folder: &Path) -> Result<PathBuf, Failed> {
    if !has_to_be_turned(file) {
        return Ok(file.to_path_buf());
    }
    std::fs::create_dir_all(folder).map_err(|_| Failed::NotReadable)?;
    let made = match turns_into(file) {
        Some(_) => readable(file, folder),
        None => linked(file, folder),
    };
    made.ok_or(Failed::NotReadable)
}

fn free_place(folder: &Path, name: &Path) -> Option<PathBuf> {
    let (stem, extension) = (name.file_stem()?, name.extension());
    let numbered = (2..=MOST_ALIKE).map(|number| {
        let mut other = PathBuf::from(format!("{} {number}", stem.to_string_lossy()));
        if let Some(extension) = extension {
            other.as_mut_os_string().push(".");
            other.as_mut_os_string().push(extension);
        }
        other
    });
    [name.to_path_buf()]
        .into_iter()
        .chain(numbered)
        .map(|name| folder.join(name))
        .find(|place| place.symlink_metadata().is_err())
}

fn linked(file: &Path, folder: &Path) -> Option<PathBuf> {
    let link = free_place(folder, Path::new(&plain_name(file)?))?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(file, &link).ok()?;
    link.exists().then_some(link)
}

fn readable(file: &Path, folder: &Path) -> Option<PathBuf> {
    let (format, extension) = turns_into(file)?;
    let name = PathBuf::from(plain_name(file)?).with_extension(extension);
    let turned = free_place(folder, &name)?;
    let mut sips = Command::new(SIPS);
    sips.args(["-s", "format", format])
        .arg(file)
        .arg("--out")
        .arg(&turned);
    let done = runs(sips, PATIENCE);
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
        assert_eq!(settle(came), Ok(folder.join("picture.png")));
        let notes = folder.join("notes.pdf");
        std::fs::write(&notes, "pdf").unwrap();
        assert_eq!(settle(Came::File(notes.clone())), Ok(notes));
        let gone = settle(Came::File(folder.join("gone.png")));
        assert_eq!(gone, Err(Failed::NotCome));
        assert_eq!(settle(Came::Nothing), Err(Failed::NotCome));
    }

    #[test]
    fn a_name_that_cannot_be_written_gets_another_one() {
        let home = tempfile::tempdir().unwrap();
        let odd = home.path().join("my \"best\"\nshot.png");
        std::fs::write(&odd, dot()).unwrap();
        assert!(has_to_be_turned(&odd));
        assert!(!has_to_be_turned(&home.path().join("plain shot.png")));
        let folder = home.path().join("1");
        let named = turned(&odd, &folder).unwrap();
        assert_eq!(named, folder.join("my 'best' shot.png"));
        assert_eq!(std::fs::read(named).unwrap(), dot());
    }

    #[test]
    fn a_picture_that_cannot_be_turned_is_not_passed_on() {
        let home = tempfile::tempdir().unwrap();
        let broken = home.path().join("broken.heic");
        std::fs::write(&broken, "no picture").unwrap();
        assert_eq!(settle(Came::File(broken)), Err(Failed::NotReadable));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn two_photos_with_one_number_stay_two() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        let jpeg = folder.join("IMG_1.JPG");
        image::RgbImage::from_pixel(16, 4, image::Rgb([20, 40, 200]))
            .save_with_format(&jpeg, image::ImageFormat::Jpeg)
            .unwrap();
        let (png, tiff) = (folder.join("a.png"), folder.join("IMG_1.tiff"));
        std::fs::write(&png, dot()).unwrap();
        for (format, made) in [("heic", folder.join("IMG_1.HEIC")), ("tiff", tiff)] {
            let mut sips = Command::new(SIPS);
            sips.args(["-s", "format", format])
                .arg(&png)
                .arg("--out")
                .arg(&made);
            assert!(runs(sips, PATIENCE));
            let turned = settle(Came::File(made)).unwrap();
            assert_eq!(image::image_dimensions(&turned).unwrap(), (8, 4));
        }
        assert_eq!(settle(Came::File(jpeg.clone())), Ok(jpeg.clone()));
        assert_eq!(image::image_dimensions(jpeg).unwrap(), (16, 4));
        assert!(folder.join("IMG_1 2.jpg").exists());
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
