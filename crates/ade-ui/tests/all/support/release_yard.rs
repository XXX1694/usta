use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use super::repo::git;
use crate::script::script;

const VERSION: &str = "0.5.0";
const SCRIPTS: [&str; 9] = [
    "build-of.sh",
    "tag.sh",
    "upload.sh",
    "identity.sh",
    "notes.sh",
    "headlines.txt",
    "sign.sh",
    "finish.sh",
    "once.py",
];
const GH: &str = r#"echo "$*" >> "$0.asked"
case "$1 $2" in
"release list") cat "$0.tags" ;;
"release view")
  case "$3" in
  usage)
    [ -f "$0.usage" ] || exit 1
    case "$*" in *"--json assets"*) echo '{"assets":[]}'; exit 0 ;; esac
    cat "$0.usage"
    ;;
  *)
    case "$*" in *"--json body"*) cat "$0.body" 2>/dev/null || exit 1; exit 0 ;; esac
    cat "$0.draft" 2>/dev/null || exit 1
    ;;
  esac
  ;;
"release edit")
  for word in "$@"; do case "$before" in --notes-file) cp "$word" "$0.page" ;; esac; before="$word"; done
  ;;
"release upload")
  case "$3" in usage) echo "uploaded $4" >> "$0.usage.uploaded" ;; esac
  ;;
"run list") case "$*" in *"--workflow check"*) cat "$0.green" 2>/dev/null ;; *"--workflow person"*) cat "$0.walked" 2>/dev/null ;; *) cat "$0.made" 2>/dev/null ;; esac || true ;;
"run view") case "$*" in *"sort | join"*) cat "$0.passed" 2>/dev/null ;; *"check / "*) cat "$0.parts" 2>/dev/null ;; *"person / "*) cat "$0.walk" 2>/dev/null ;; *) cat "$0.ended" 2>/dev/null ;; esac || true ;;
"run download") touch "$7/Usta.dmg" ;;
"api repos/{owner}/{repo}/commits/tags/"*) cat "$0.named" 2>/dev/null || git rev-parse --verify --quiet "refs/tags/${2##*/}^{commit}" ;;
esac"#;

const BUNDLE: &str = r#"mkdir -p target/bundle
echo "build $USTA_BUILD, signed $USTA_SIGN, told $USTA_NOTARY" > target/bundle/Usta-0.5.0.dmg
[ ! -f bin/meanwhile ] || . bin/meanwhile"#;
const WRAP: &str = r#"echo "wrapped $(cat "$1/Contents/MacOS/Usta"), signed $USTA_SIGN" > target/bundle/Usta-0.5.0.dmg"#;
const HDIUTIL: &str = r#"[ "$1" = attach ] || exit 0
for word in "$@"; do case "$before" in -mountpoint) to="$word" ;; esac; before="$word"; done
mkdir -p "$to/Usta.app/Contents/MacOS"
echo "what GitHub built" > "$to/Usta.app/Contents/MacOS/Usta""#;
const IMAGE: &str = r#"echo "$2 ($3)" >> "$1""#;
const SECURITY: &str = r#"cat "$0.keys" 2>/dev/null || true"#;
const CODESIGN: &str = r#"echo "codesign $*" >> "$0.asked"
case "$1" in -dv) cat "$0.team" >&2 ;; esac"#;
const XCRUN: &str = r#"echo "xcrun $*" >> "$(dirname "$0")/codesign.asked"
case "$1 $2" in
"notarytool history") [ -f "$0.profile" ] ;;
"notarytool submit") cat "$0.verdict" ;;
"notarytool log") echo "the log of $3" ;;
"stapler validate") [ -f "$0.ticket" ] ;;
"stapler staple")
  left="$(cat "$0.busy" 2>/dev/null || echo 0)"
  [ "$left" -eq 0 ] || { echo "$((left - 1))" > "$0.busy"; exit 68; } ;;
esac"#;

const OF_THE_PAGE: [&str; 2] = ["whats-new.sh", "tongues.sh"];

pub struct Yard {
    pub room: TempDir,
}

impl Yard {
    pub fn with(published: &[&str]) -> Self {
        let yard = Self {
            room: tempfile::tempdir().unwrap(),
        };
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        fs::create_dir_all(yard.path("scripts/release")).unwrap();
        for name in SCRIPTS.iter().chain(&OF_THE_PAGE) {
            let to = yard.path("scripts/release").join(name);
            fs::copy(from.join("release").join(name), to).unwrap();
        }
        for name in ["publish.sh", "green.sh", "walked.sh"] {
            fs::copy(from.join(name), yard.path("scripts").join(name)).unwrap();
        }
        fs::create_dir_all(yard.path("scripts/usage")).unwrap();
        fs::copy(
            from.join("usage/version.sh"),
            yard.path("scripts/usage/version.sh"),
        )
        .unwrap();
        let manifest = format!("[workspace.package]\nversion = \"{VERSION}\"\n");
        fs::write(yard.path("Cargo.toml"), manifest).unwrap();
        fs::write(yard.path("CHANGELOG.md"), "# Changelog\n").unwrap();
        fs::write(yard.path(".gitignore"), "bin/\ntarget/\n").unwrap();
        script(&yard.path("bin/gh"), GH);
        script(&yard.path("scripts/bundle-macos.sh"), BUNDLE);
        script(&yard.path("scripts/release/image.sh"), IMAGE);
        script(&yard.path("scripts/release/wrap.sh"), WRAP);
        script(&yard.path("bin/hdiutil"), HDIUTIL);
        script(&yard.path("bin/security"), SECURITY);
        script(&yard.path("bin/codesign"), CODESIGN);
        script(&yard.path("bin/xcrun"), XCRUN);
        fs::write(yard.path("bin/gh.tags"), published.join("\n")).unwrap();
        yard.git(&["init", "--quiet"]);
        yard.git(&["add", "-A"]);
        yard.commit("a release");
        yard.git(&["update-ref", "refs/remotes/origin/beta", "HEAD"]);
        yard
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.room.path().join(relative)
    }

    pub fn git(&self, args: &[&str]) {
        git(self.room.path(), args);
    }

    pub fn commit(&self, message: &str) {
        self.git(&[
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            message,
        ]);
    }

    pub fn run(&self, name: &str, args: &[&str]) -> Output {
        let bin = self.path("bin");
        Command::new("/bin/sh")
            .arg(self.path("scripts").join(name))
            .args(args)
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env_remove("USTA_CRATES")
            .env_remove("USTA_TEST_JOBS")
            .output()
            .unwrap()
    }

    pub fn asks(&self, tag: &str) -> Result<String, String> {
        self.git(&["tag", "--force", "--no-sign", tag]);
        let told = self.run("release/tag.sh", &[tag]);
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        match told.status.success() {
            true => Ok(text(&told.stdout)),
            false => Err(text(&told.stderr)),
        }
    }

    pub fn asked_of_github(&self) -> String {
        fs::read_to_string(self.path("bin/gh.asked")).unwrap_or_default()
    }

    pub fn with_check_lint_stands(&self) {
        script(&self.path("scripts/no-comments.sh"), "exit 0");
        script(&self.path("scripts/crate-arrows.sh"), "exit 0");
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/only-on-the-mac.txt");
        fs::copy(from, self.path("scripts/only-on-the-mac.txt")).unwrap();
    }
}

pub fn a_yard_with_a_tag() -> Yard {
    let yard = Yard::with(&["v0.5.0-beta.27"]);
    yard.git(&["clone", "--quiet", "--bare", ".", "target/origin.git"]);
    yard.git(&["remote", "add", "origin", "target/origin.git"]);
    yard.git(&["push", "--quiet", "origin", "HEAD:refs/heads/beta"]);
    yard.git(&["tag", "--no-sign", "v0.5.0-beta.28"]);
    yard
}

fn reports(yard: &Yard, folder: &str, result: &str) {
    let head = git(yard.room.path(), &["rev-parse", "HEAD"]);
    let report = yard.path(&format!("target/{folder}/{head}.txt"));
    fs::create_dir_all(report.parent().unwrap()).unwrap();
    fs::write(
        report,
        format!("commit         {head}\nresult         {result}\n"),
    )
    .unwrap();
}

pub fn checked(yard: &Yard, result: &str) {
    reports(yard, "check", result);
}

pub fn walked(yard: &Yard) {
    reports(yard, "walked", "passed");
}
