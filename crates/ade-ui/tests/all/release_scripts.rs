use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::script::script;

const VERSION: &str = "0.5.0";
const SCRIPTS: [&str; 4] = ["build-of.sh", "tag.sh", "upload.sh", "notes.md"];
const GH: &str = r#"echo "$*" >> "$0.asked"
case "$1 $2" in
"release list") cat "$0.tags" ;;
"release view") cat "$0.draft" 2>/dev/null || exit 1 ;;
esac"#;

const BUNDLE: &str = r#"mkdir -p target/bundle
echo "build $USTA_BUILD" > target/bundle/Usta-0.5.0.dmg"#;
const IMAGE: &str = r#"echo "$2 ($3)" >> "$1""#;

struct Yard {
    room: TempDir,
}

impl Yard {
    fn with(published: &[&str]) -> Self {
        let yard = Self {
            room: tempfile::tempdir().unwrap(),
        };
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        fs::create_dir_all(yard.path("scripts/release")).unwrap();
        for name in SCRIPTS {
            let to = yard.path("scripts/release").join(name);
            fs::copy(from.join("release").join(name), to).unwrap();
        }
        fs::copy(from.join("publish.sh"), yard.path("scripts/publish.sh")).unwrap();
        let manifest = format!("[workspace.package]\nversion = \"{VERSION}\"\n");
        fs::write(yard.path("Cargo.toml"), manifest).unwrap();
        fs::write(yard.path(".gitignore"), "bin/\ntarget/\n").unwrap();
        script(&yard.path("bin/gh"), GH);
        script(&yard.path("scripts/bundle-macos.sh"), BUNDLE);
        script(&yard.path("scripts/release/image.sh"), IMAGE);
        fs::write(yard.path("bin/gh.tags"), published.join("\n")).unwrap();
        yard.git(&["init", "--quiet"]);
        yard.git(&["add", "-A"]);
        yard.commit("a release");
        yard.git(&["update-ref", "refs/remotes/origin/beta", "HEAD"]);
        yard
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.room.path().join(relative)
    }

    fn git(&self, args: &[&str]) {
        let mut git = Command::new("/usr/bin/git");
        let git = git.current_dir(self.room.path());
        let git = git.args([
            "-c",
            "user.name=Usta",
            "-c",
            "user.email=usta@example.invalid",
        ]);
        assert!(git.args(args).status().unwrap().success(), "{args:?}");
    }

    fn commit(&self, message: &str) {
        self.git(&[
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            message,
        ]);
    }

    fn run(&self, name: &str, args: &[&str]) -> Output {
        let bin = self.path("bin");
        Command::new("/bin/sh")
            .arg(self.path("scripts").join(name))
            .args(args)
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .output()
            .unwrap()
    }

    fn asks(&self, tag: &str) -> Result<String, String> {
        self.git(&["tag", "--force", "--no-sign", tag]);
        let told = self.run("release/tag.sh", &[tag]);
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        match told.status.success() {
            true => Ok(text(&told.stdout)),
            false => Err(text(&told.stderr)),
        }
    }

    fn asked_of_github(&self) -> String {
        fs::read_to_string(self.path("bin/gh.asked")).unwrap_or_default()
    }
}

#[test]
fn a_tag_of_this_version_with_a_new_number_goes_out() {
    let yard = Yard::with(&["v0.4.0-beta.25", "v0.5.0-beta.27", "v0.1.0"]);
    assert_eq!(
        yard.asks("v0.5.0-beta.28").unwrap(),
        "build=28\npublished=false"
    );
    let first = Yard::with(&[]);
    assert_eq!(
        first.asks("v0.5.0-beta.1").unwrap(),
        "build=1\npublished=false"
    );
}

#[test]
fn a_release_that_is_out_is_left_alone() {
    let yard = Yard::with(&["v0.5.0-beta.27", "v0.5.0-beta.28"]);
    assert_eq!(
        yard.asks("v0.5.0-beta.28").unwrap(),
        "build=28\npublished=true"
    );
}

#[test]
fn a_tag_that_would_mislead_an_installed_usta_is_refused() {
    let yard = Yard::with(&["v0.5.0-beta.27", "v0.6.0-beta.9"]);
    for (tag, why) in [
        ("v0.5.0", "it is not v0.5.0-beta.<number>"),
        ("v0.5.0-beta", "it is not v0.5.0-beta.<number>"),
        ("v0.5.0-rc.30", "it is not v0.5.0-beta.<number>"),
        ("v0.5.0-beta.3x", "it is not v0.5.0-beta.<number>"),
        ("v0.5.0-beta.030", "it is not v0.5.0-beta.<number>"),
        ("v0.4.0-beta.30", "it is not v0.5.0-beta.<number>"),
        (
            "v0.5.0-beta.26",
            "v0.5.0-beta.27 is out already and is not older",
        ),
        (
            "v0.5.0-beta.30",
            "v0.6.0-beta.9 is out already and is not older",
        ),
    ] {
        let refused = yard.asks(tag).unwrap_err();
        assert_eq!(refused, format!("{tag} is not published: {why}"));
    }
}

#[test]
fn a_commit_that_is_not_in_beta_is_not_published() {
    let yard = Yard::with(&[]);
    yard.commit("nobody has merged it");
    let refused = yard.asks("v0.5.0-beta.28").unwrap_err();
    assert!(refused.ends_with("its commit is not in beta"), "{refused}");
    yard.git(&["checkout", "--quiet", "--detach", "HEAD~1"]);
    let told = yard.run("release/tag.sh", &["v0.5.0-beta.28"]);
    let refused = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(refused.contains("it names another commit"), "{refused}");
}

#[test]
fn a_draft_that_a_stopped_run_left_is_finished_and_a_release_is_not_touched() {
    let yard = Yard::with(&[]);
    fs::write(yard.path("Usta.dmg"), "an image").unwrap();
    let image = yard.path("Usta.dmg").to_string_lossy().into_owned();
    let upload = |draft: Option<&str>| {
        fs::remove_file(yard.path("bin/gh.asked")).ok();
        fs::remove_file(yard.path("bin/gh.draft")).ok();
        if let Some(draft) = draft {
            fs::write(yard.path("bin/gh.draft"), draft).unwrap();
        }
        let told = yard.run("release/upload.sh", &["v0.5.0-beta.28", &image]);
        assert!(told.status.success(), "{told:?}");
        let asked = yard.asked_of_github();
        let acts = asked
            .lines()
            .filter(|line| !line.starts_with("release view"));
        acts.map(|line| line.split(' ').nth(1).unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(upload(None), ["create"]);
    assert_eq!(upload(Some("true")), ["upload", "edit"]);
    assert!(upload(Some("false")).is_empty());
}

fn a_yard_with_a_tag() -> Yard {
    let yard = Yard::with(&["v0.5.0-beta.27"]);
    yard.git(&["clone", "--quiet", "--bare", ".", "target/origin.git"]);
    yard.git(&["remote", "add", "origin", "target/origin.git"]);
    yard.git(&["push", "--quiet", "origin", "HEAD:refs/heads/beta"]);
    yard.git(&["tag", "--no-sign", "v0.5.0-beta.28"]);
    yard
}

fn checked(yard: &Yard, result: &str) {
    let mut asked = Command::new("/usr/bin/git");
    let asked = asked.current_dir(yard.room.path());
    let head = asked.args(["rev-parse", "HEAD"]).output().unwrap().stdout;
    let head = String::from_utf8(head).unwrap();
    let report = yard.path(&format!("target/check/{}.txt", head.trim()));
    fs::create_dir_all(report.parent().unwrap()).unwrap();
    fs::write(
        report,
        format!("commit         {head}result         {result}\n"),
    )
    .unwrap();
}

#[test]
fn a_release_from_this_mac_needs_a_green_check_of_its_commit() {
    let yard = a_yard_with_a_tag();
    let refuses = |why: &str| {
        let told = yard.run("publish.sh", &["v0.5.0-beta.28"]);
        assert!(!told.status.success());
        let refused = String::from_utf8_lossy(&told.stderr).into_owned();
        assert!(refused.contains(why), "{refused}");
        assert!(!yard.asked_of_github().contains("release create"));
    };
    refuses("scripts/check.sh is not green on this commit");
    checked(&yard, "failed");
    refuses("scripts/check.sh is not green on this commit");
    checked(&yard, "passed");
    fs::write(yard.path("new.txt"), "not committed").unwrap();
    refuses("there are uncommitted changes");
}

#[test]
fn a_release_from_this_mac_carries_the_number_of_its_tag() {
    let yard = a_yard_with_a_tag();
    checked(&yard, "passed");
    let told = yard.run("publish.sh", &["v0.5.0-beta.28"]);
    assert!(told.status.success(), "{told:?}");
    let image = fs::read_to_string(yard.path("target/bundle/Usta.dmg")).unwrap();
    assert_eq!(image, "build 28\n0.5.0 (28)\n");
    let asked = yard.asked_of_github();
    let made = asked.lines().last().unwrap();
    assert!(made.starts_with("release create v0.5.0-beta.28 "), "{made}");
    for word in [
        "/Usta.dmg",
        "--verify-tag",
        "--latest",
        "notes.md",
        "Usta 0.5.0-beta.28",
    ] {
        assert!(made.contains(word), "{word} in {made}");
    }
}
