use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::enclosed;
use ade_core::pointed::{self, Recalled};
use ade_words as say;
use gpui_kit::RenderImage;
use gpui_kit::assets::IconName;
use image::imageops::FilterType;
use image::{DynamicImage, Frame, ImageDecoder, ImageReader};

const LARGEST_FILE: u64 = 64 * 1024 * 1024;
const SIPS: &str = "/usr/bin/sips";
const QUICK_LOOK: &str = "/usr/bin/qlmanage";
const PATIENCE: Duration = Duration::from_secs(6);
const LOOKS_EVERY: Duration = Duration::from_millis(20);
const PICTURES: [&str; 11] = [
    "png", "jpg", "jpeg", "gif", "webp", "heic", "heif", "avif", "tiff", "tif", "bmp",
];
const FILMS: [&str; 6] = ["mp4", "mov", "m4v", "webm", "avi", "mkv"];
const PAGES: [&str; 7] = ["pdf", "doc", "docx", "pages", "key", "xlsx", "numbers"];
const SOUNDS: [&str; 6] = ["mp3", "wav", "m4a", "aac", "flac", "ogg"];
const TABLES: [&str; 5] = ["csv", "tsv", "xls", "xlsx", "numbers"];
const PAPERS: [&str; 8] = ["pdf", "doc", "docx", "pages", "rtf", "md", "txt", "key"];
const ARCHIVES: [&str; 7] = ["zip", "gz", "tar", "tgz", "7z", "rar", "dmg"];
const CODE: [&str; 24] = [
    "rs", "swift", "kt", "dart", "ts", "tsx", "js", "jsx", "go", "py", "rb", "java", "c", "h",
    "cpp", "cs", "php", "sql", "sh", "json", "yaml", "yml", "toml", "html",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Picture,
    Film,
    Sound,
    Table,
    Paper,
    Archive,
    Code,
    Folder,
    File,
}

#[derive(Clone)]
pub(crate) struct Seen {
    pub kind: Kind,
    pub bytes: u64,
    pub size: Option<(u32, u32)>,
    pub still: Option<Arc<RenderImage>>,
    pub element: Option<Recalled>,
}

pub(crate) fn without_lines(path: &Path) -> PathBuf {
    match path.to_str().map(enclosed::parted) {
        Some((file, Some(_))) => file.into(),
        _ => path.to_owned(),
    }
}

fn extension(path: &Path) -> String {
    let path = without_lines(path);
    let known = path.extension().unwrap_or_default();
    known.to_string_lossy().to_lowercase()
}

impl Kind {
    pub(crate) fn of(path: &Path) -> Self {
        let known = extension(path);
        let known = known.as_str();
        let families: [(&[&str], Kind); 7] = [
            (&PICTURES, Kind::Picture),
            (&FILMS, Kind::Film),
            (&SOUNDS, Kind::Sound),
            (&TABLES, Kind::Table),
            (&PAPERS, Kind::Paper),
            (&ARCHIVES, Kind::Archive),
            (&CODE, Kind::Code),
        ];
        let found = families
            .into_iter()
            .find(|(family, _)| family.contains(&known));
        found.map_or(Kind::File, |(_, kind)| kind)
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Kind::Picture => IconName::Image,
            Kind::Film => IconName::Film,
            Kind::Sound => IconName::Music,
            Kind::Table => IconName::FileSpreadsheet,
            Kind::Paper => IconName::FileText,
            Kind::Archive => IconName::FileArchive,
            Kind::Code => IconName::FileCode,
            Kind::Folder => IconName::Folder,
            Kind::File => IconName::File,
        }
    }

    pub(crate) fn word(self) -> &'static str {
        match self {
            Kind::Picture => say::window::picture(),
            Kind::Film => say::window::film(),
            Kind::Sound => say::window::sound(),
            Kind::Table => say::window::table(),
            Kind::Paper => say::window::document(),
            Kind::Archive => say::window::archive(),
            Kind::Code => say::window::code(),
            Kind::Folder => say::window::folder(),
            Kind::File => say::window::file(),
        }
    }
}

fn has_a_face(kind: Kind, path: &Path) -> bool {
    matches!(kind, Kind::Picture | Kind::Film)
        || (kind != Kind::Folder && PAGES.contains(&extension(path).as_str()))
}

pub(crate) fn is_a_picture(path: &Path) -> bool {
    Kind::of(path) == Kind::Picture
}

pub(crate) fn look(path: &Path, longest: u32) -> Option<Seen> {
    let path = &without_lines(path);
    let known = std::fs::metadata(path).ok()?;
    let kind = match known.is_dir() {
        true => Kind::Folder,
        false => Kind::of(path),
    };
    let bytes = known.len();
    let found = (has_a_face(kind, path) && (bytes <= LARGEST_FILE || kind == Kind::Film))
        .then(|| match kind {
            Kind::Picture => picture(path, longest),
            _ => quick_look(path, longest).map(|still| (still, None)),
        })
        .flatten();
    let (still, size) = found.map_or((None, None), |(still, size)| (Some(still), size));
    Some(Seen {
        kind,
        bytes,
        size,
        still,
        element: element_on(path),
    })
}

fn element_on(path: &Path) -> Option<Recalled> {
    let words = pointed::words_of(&path.to_string_lossy())?;
    pointed::read(&std::fs::read_to_string(words).ok()?)
}

pub(crate) fn is_an_element(path: &Path) -> bool {
    pointed::is_a_picture_of_one(&path.to_string_lossy())
}

type Found = (Arc<RenderImage>, Option<(u32, u32)>);

fn picture(path: &Path, longest: u32) -> Option<Found> {
    let picture = match read(path) {
        Some(picture) => picture,
        None => read(&made_plain(path)?.1)?,
    };
    let size = (picture.width(), picture.height());
    Some((drawn(picture, longest), Some(size)))
}

pub(crate) fn look_at(bytes: Vec<u8>, longest: u32) -> Option<Seen> {
    let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let picture = decoded(bytes)?;
    Some(Seen {
        kind: Kind::Picture,
        bytes: length,
        size: Some((picture.width(), picture.height())),
        still: Some(drawn(picture, longest)),
        element: None,
    })
}

fn read(path: &Path) -> Option<DynamicImage> {
    decoded(std::fs::read(path).ok()?)
}

fn decoded(bytes: Vec<u8>) -> Option<DynamicImage> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut decoder = reader.into_decoder().ok()?;
    let turned = decoder.orientation().ok();
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    if let Some(turned) = turned {
        picture.apply_orientation(turned);
    }
    Some(picture)
}

fn drawn(picture: DynamicImage, longest: u32) -> Arc<RenderImage> {
    let picture = match picture.width().max(picture.height()) > longest {
        true => picture.resize(longest, longest, FilterType::Triangle),
        false => picture,
    };
    let mut picture = picture.into_rgba8();
    for pixel in picture.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![Frame::new(picture)]))
}

struct Scrap(PathBuf);

impl Drop for Scrap {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn scrap() -> Option<Scrap> {
    let name = format!("usta-look-{}", uuid::Uuid::now_v7().simple());
    let folder = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&folder).ok()?;
    Some(Scrap(folder))
}

fn made_plain(path: &Path) -> Option<(Scrap, PathBuf)> {
    let scrap = scrap()?;
    let plain = scrap.0.join("plain.png");
    let mut sips = Command::new(SIPS);
    sips.args(["-s", "format", "png"])
        .arg(path)
        .arg("--out")
        .arg(&plain);
    (runs(sips, PATIENCE) && plain.exists()).then_some((scrap, plain))
}

fn quick_look(path: &Path, longest: u32) -> Option<Arc<RenderImage>> {
    let scrap = scrap()?;
    let mut look = Command::new(QUICK_LOOK);
    look.args(["-t", "-s", &longest.to_string(), "-o"])
        .arg(&scrap.0)
        .arg(path);
    if !runs(look, PATIENCE) {
        return None;
    }
    let made = std::fs::read_dir(&scrap.0).ok()?.flatten().next()?;
    Some(drawn(read(&made.path())?, longest))
}

pub(super) fn runs(mut command: Command, patience: Duration) -> bool {
    let started = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = started else {
        return false;
    };
    let since = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if since.elapsed() < patience => std::thread::sleep(LOOKS_EVERY),
            _ => {
                child.kill().ok();
                child.wait().ok();
                return false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(path: &Path) {
        image::RgbImage::from_pixel(80, 40, image::Rgb([200, 40, 40]))
            .save(path)
            .unwrap();
    }

    #[test]
    fn a_picture_is_seen_small_and_remembers_its_size() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("wide.png");
        wide(&file);
        let seen = look(&file, 20).unwrap();
        assert_eq!((seen.kind, seen.size), (Kind::Picture, Some((80, 40))));
        let still = seen.still.unwrap();
        assert_eq!(i32::from(still.size(0).width), 20);
        assert_eq!(&still.as_bytes(0).unwrap()[..4], [40, 40, 200, 255]);
    }

    #[test]
    fn what_has_no_face_is_still_told_by_its_kind() {
        let home = tempfile::tempdir().unwrap();
        let (code, broken) = (home.path().join("main.rs"), home.path().join("x.png"));
        std::fs::write(&code, "fn main() {}").unwrap();
        std::fs::write(&broken, "no picture").unwrap();
        let seen = look(&code, 20).unwrap();
        assert_eq!((seen.kind, seen.bytes), (Kind::Code, 12));
        assert_eq!(look(home.path(), 20).unwrap().kind, Kind::Folder);
        let seen = look(&broken, 20).unwrap();
        assert!(seen.kind == Kind::Picture && seen.still.is_none());
        assert!(look(&home.path().join("gone.png"), 20).is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_picture_of_a_phone_is_seen_too() {
        let home = tempfile::tempdir().unwrap();
        let (png, heic) = (home.path().join("a.png"), home.path().join("a.heic"));
        wide(&png);
        let mut sips = Command::new(SIPS);
        sips.args(["-s", "format", "heic"])
            .arg(&png)
            .arg("--out")
            .arg(&heic);
        assert!(runs(sips, PATIENCE));
        let seen = look(&heic, 20).unwrap();
        assert_eq!(seen.size, Some((80, 40)));
        assert!(seen.still.is_some());
    }
}
