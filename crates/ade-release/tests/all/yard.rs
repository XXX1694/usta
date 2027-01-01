use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_release::{Going, Offer, Place, Signer, stage};
use tempfile::TempDir;

use crate::page::{Page, Serves};

pub struct Yard {
    pub folder: TempDir,
    pub room: PathBuf,
    pub place: PathBuf,
}

pub struct App<'a> {
    pub build: u32,
    pub identity: &'a str,
    pub least_macos: &'a str,
    pub does: &'a str,
}

impl Default for App<'_> {
    fn default() -> Self {
        Self {
            build: 31,
            identity: "dev.usta.app",
            least_macos: "13.0",
            does: "",
        }
    }
}

pub fn runs(program: &str, with: &[&str], paths: &[&Path]) {
    let done = Command::new(program)
        .args(with)
        .args(paths)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{program}: {said}");
}

pub fn ends(pid: i32) {
    let pid = pid.to_string();
    runs("/bin/kill", &["-9", &pid], &[]);
}

const KNOWN_TO_MACOS: &str = "usta-stand-ins/apps";
const PROGRAM: &str = "Contents/MacOS/Usta";
const INFO: &str = "Contents/Info.plist";
const IS_KNOWN: &str = "known";
const BUILDS: &str = "builds";
const NOISE: &str = "Contents/Resources/noise";
const SEAL: &str = "Contents/_CodeSignature/CodeResources";

fn info_of(app: &App<'_>) -> String {
    format!(
        "<plist version=\"1.0\"><dict>\
         <key>CFBundleIdentifier</key><string>{}</string>\
         <key>CFBundleExecutable</key><string>Usta</string>\
         <key>CFBundlePackageType</key><string>APPL</string>\
         <key>CFBundleShortVersionString</key><string>0.6.0</string>\
         <key>CFBundleVersion</key><string>{}</string>\
         <key>LSMinimumSystemVersion</key><string>{}</string></dict></plist>",
        app.identity, app.build, app.least_macos
    )
}

fn program_of(app: &App<'_>) -> String {
    let opens = format!("[ \"$1\" = --begins ] || echo {} >> \"$1\"", app.build);
    format!("#!/bin/sh\n{opens}\n{}\n", app.does)
}

fn kept_for(info: &str, program: &str) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    (info, program).hash(&mut hasher);
    let folder = std::env::temp_dir().join(KNOWN_TO_MACOS);
    folder.join(format!("{:x}", hasher.finish()))
}

fn built(bundle: &Path, app: &App<'_>) {
    let program = bundle.join(PROGRAM);
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::create_dir_all(bundle.join("Contents/Resources")).unwrap();
    fs::write(bundle.join(INFO), info_of(app)).unwrap();
    fs::write(&program, program_of(app)).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(bundle.join(NOISE), noise(app.build)).unwrap();
    runs("/usr/bin/codesign", &["--force", "--sign", "-"], &[bundle]);
}

fn is_whole(bundle: &Path, app: &App<'_>) -> bool {
    let says = |file: &str, wanted: String| {
        fs::read_to_string(bundle.join(file)).is_ok_and(|said| said == wanted)
    };
    let stands = |file: &str| bundle.join(file).is_file();
    says(INFO, info_of(app)) && says(PROGRAM, program_of(app)) && stands(NOISE) && stands(SEAL)
}

fn known_to_macos(app: &App<'_>) -> PathBuf {
    let kept = kept_for(&info_of(app), &program_of(app));
    let bundle = kept.join("Usta.app");
    let is_known = || kept.join(IS_KNOWN).exists() && is_whole(&bundle, app);
    if is_known() {
        return bundle;
    }
    let folder = std::env::temp_dir().join(KNOWN_TO_MACOS);
    fs::create_dir_all(&folder).unwrap();
    let one_builds_at_a_time = fs::File::create(folder.join(BUILDS)).unwrap();
    one_builds_at_a_time.lock().unwrap();
    if !is_known() {
        let _ = fs::remove_dir_all(&kept);
        built(&bundle, app);
        let _ = Command::new(bundle.join(PROGRAM)).arg("--begins").status();
        fs::write(kept.join(IS_KNOWN), "").unwrap();
    }
    bundle
}

fn laid_out(from: &Path, to: &Path, inside: &Path) {
    for entry in fs::read_dir(from.join(inside)).unwrap() {
        let inside = inside.join(entry.unwrap().file_name());
        let (kept, new) = (from.join(&inside), to.join(&inside));
        if kept.is_dir() {
            fs::create_dir_all(&new).unwrap();
            laid_out(from, to, &inside);
        } else if inside == Path::new(PROGRAM) {
            fs::remove_file(&new).ok();
            fs::hard_link(&kept, &new).unwrap();
        } else {
            fs::copy(&kept, &new).unwrap();
        }
    }
}

pub fn put_app(bundle: &Path, app: &App<'_>) {
    fs::create_dir_all(bundle).unwrap();
    laid_out(&known_to_macos(app), bundle, Path::new(""));
}

fn runs_the_program_macos_knows(bundle: &Path) {
    let read = |file: &str| fs::read_to_string(bundle.join(file)).unwrap();
    let known = kept_for(&read(INFO), &read(PROGRAM)).join("Usta.app");
    if known.exists() {
        fs::remove_file(bundle.join(PROGRAM)).unwrap();
        fs::hard_link(known.join(PROGRAM), bundle.join(PROGRAM)).unwrap();
    }
}

fn noise(seed: u32) -> Vec<u8> {
    let mut state = u64::from(seed) + 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()
    };
    (0..200_000).flat_map(|_| next()).collect()
}

pub fn image_of(source: &Path) -> Vec<u8> {
    let image = source.with_extension("dmg");
    let with = [
        "create",
        "-quiet",
        "-ov",
        "-fs",
        "HFS+",
        "-format",
        "UDZO",
        "-srcfolder",
    ];
    runs("/usr/bin/hdiutil", &with, &[source, &image]);
    fs::read(&image).unwrap()
}

pub fn image_with(app: &App<'_>) -> Vec<u8> {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("Usta.app"), app);
    image_of(&source)
}

pub fn offer(bytes: &[u8], build: u32) -> Offer {
    use std::io::Write as _;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    let told = Command::new("/usr/bin/shasum")
        .args(["-a", "256"])
        .arg(file.path())
        .output()
        .unwrap();
    let told = String::from_utf8(told.stdout).unwrap();
    let digest = format!("sha256:{}", told.split(' ').next().unwrap());
    let asset = serde_json::json!({ "name": "Usta.dmg", "size": bytes.len(), "digest": digest });
    let answer =
        serde_json::json!({ "tag_name": format!("v0.6.0-beta.{build}"), "assets": [asset] });
    Offer::from_answer(&answer.to_string()).unwrap()
}

pub fn page_of(bytes: &[u8]) -> Page {
    Page::with(Serves {
        bytes: bytes.to_vec(),
        ..Serves::default()
    })
}

impl Yard {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let home = folder.path().canonicalize().unwrap();
        let place = home.join("Apps/Usta.app");
        put_app(
            &place,
            &App {
                build: 30,
                ..App::default()
            },
        );
        Self {
            folder,
            room: home.join("update"),
            place,
        }
    }

    pub fn beside(&self) -> Vec<String> {
        let inside = fs::read_dir(self.place.parent().unwrap()).unwrap();
        let mut names: Vec<String> = inside
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    pub fn build(&self) -> u32 {
        let info = fs::read_to_string(self.place.join("Contents/Info.plist")).unwrap();
        let build = ade_release::plist_value(&info, "CFBundleVersion").unwrap();
        build.parse().unwrap()
    }

    pub fn staged(
        &self,
        bytes: &[u8],
        build: u32,
        signer: &Signer,
    ) -> Result<ade_release::Staged, ade_release::Fault> {
        let going = Going::default();
        let (page, offer) = (page_of(bytes), offer(bytes, build));
        let image = ade_release::fetch(&page.web, &offer, &self.room, &going)?;
        let place = Place::at(&self.place)?;
        let staged = stage(&image, &offer, &place, signer, &self.room, &going)?;
        runs_the_program_macos_knows(&staged.bundle);
        Ok(staged)
    }
}
