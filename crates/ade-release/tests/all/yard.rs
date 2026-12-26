use std::fs;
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

pub fn put_app(bundle: &Path, app: &App<'_>) {
    let program = bundle.join("Contents/MacOS/Usta");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::create_dir_all(bundle.join("Contents/Resources")).unwrap();
    let info = format!(
        "<plist version=\"1.0\"><dict>\
         <key>CFBundleIdentifier</key><string>{}</string>\
         <key>CFBundleExecutable</key><string>Usta</string>\
         <key>CFBundlePackageType</key><string>APPL</string>\
         <key>CFBundleShortVersionString</key><string>0.6.0</string>\
         <key>CFBundleVersion</key><string>{}</string>\
         <key>LSMinimumSystemVersion</key><string>{}</string></dict></plist>",
        app.identity, app.build, app.least_macos
    );
    fs::write(bundle.join("Contents/Info.plist"), info).unwrap();
    let opens = format!("[ \"$1\" = --begins ] || echo {} >> \"$1\"", app.build);
    let said = format!("#!/bin/sh\n{opens}\n{}\n", app.does);
    fs::write(&program, said).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(bundle.join("Contents/Resources/noise"), noise(app.build)).unwrap();
    runs("/usr/bin/codesign", &["--force", "--sign", "-"], &[bundle]);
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
        stage(&image, &offer, &place, signer, &self.room, &going)
    }
}
