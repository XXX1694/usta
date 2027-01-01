use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::script::script;

const GH: &str = r#"echo "$*" >> "$0.asked"
[ ! -f "$0.says" ] || { cat "$0.says"; exit 0; }
[ -f "$0.answer" ] || exit 1
[ "$1 $2 $3" = "api repos/XXX1694/usta/releases/latest --jq" ] || exit 2
jq -r "$4" < "$0.answer""#;
const CASK: &str = "Casks/usta.rb";
const HASH: &str = "825030a129e7a9dd119bfe159d6128631464470fbd1fe85cc5263579fc4f006a";
const OTHER: &str = "0000000000000000000000000000000000000000000000000000000000000001";

struct Tap {
    room: TempDir,
}

impl Tap {
    fn new() -> Self {
        let tap = Self {
            room: tempfile::tempdir().unwrap(),
        };
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../homebrew-usta");
        fs::create_dir_all(tap.path("Casks")).unwrap();
        for file in [CASK, "follow.sh"] {
            fs::copy(from.join(file), tap.path(file)).unwrap();
        }
        script(&tap.path("bin/gh"), GH);
        tap
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.room.path().join(relative)
    }

    fn cask(&self) -> String {
        fs::read_to_string(self.path(CASK)).unwrap()
    }

    fn github_answers(&self, release: &Value) {
        fs::remove_file(self.path("bin/gh.says")).ok();
        fs::write(self.path("bin/gh.answer"), release.to_string()).unwrap();
    }

    fn github_says(&self, lines: &str) {
        fs::write(self.path("bin/gh.says"), lines).unwrap();
    }

    fn github_refuses(&self) {
        fs::remove_file(self.path("bin/gh.says")).ok();
        fs::remove_file(self.path("bin/gh.answer")).ok();
    }

    fn follows(&self) -> Output {
        let path = format!("{}:/usr/bin:/bin", self.path("bin").display());
        let mut sh = Command::new("/bin/sh");
        let sh = sh.arg(self.path("follow.sh")).env("PATH", path);
        sh.output().unwrap()
    }
}

fn release(tag: &str, files: &[(&str, Option<&str>)]) -> Value {
    let files: Vec<Value> = files
        .iter()
        .map(|(name, digest)| json!({ "name": name, "digest": digest }))
        .collect();
    json!({ "tag_name": tag, "assets": files })
}

fn image(hash: &str) -> (&'static str, Option<String>) {
    ("Usta.dmg", Some(format!("sha256:{hash}")))
}

fn with_an_image(tag: &str, hash: &str) -> Value {
    let (name, digest) = image(hash);
    let other = format!("sha256:{OTHER}");
    release(
        tag,
        &[
            ("Usta-notes.txt", Some(other.as_str())),
            (name, digest.as_deref()),
        ],
    )
}

fn changed(before: &str, after: &str) -> Vec<String> {
    assert_eq!(before.lines().count(), after.lines().count());
    let pairs = before.lines().zip(after.lines());
    let moved = pairs.filter(|(old, new)| old != new);
    moved.map(|(_, new)| new.to_owned()).collect()
}

#[test]
fn a_new_release_moves_the_two_lines_of_the_cask_and_nothing_else() {
    let tap = Tap::new();
    let before = tap.cask();
    tap.github_answers(&with_an_image("v0.15.0-beta.43", HASH));
    let told = tap.follows();
    assert!(told.status.success(), "{told:?}");
    assert_eq!(String::from_utf8_lossy(&told.stdout), "0.15.0,43\n");
    let after = tap.cask();
    assert_eq!(
        changed(&before, &after),
        [
            "  version \"0.15.0,43\"".to_owned(),
            format!("  sha256 \"{HASH}\""),
        ]
    );

    let told = tap.follows();
    assert!(told.status.success(), "{told:?}");
    assert_eq!(tap.cask(), after, "a second look changes nothing");

    tap.github_answers(&with_an_image("v0.13.1-beta.41", OTHER));
    let told = tap.follows();
    assert!(told.status.success(), "{told:?}");
    let back = changed(&after, &tap.cask());
    assert_eq!(
        back[0], "  version \"0.13.1,41\"",
        "the newest may be older"
    );
    assert_eq!(back.len(), 2);
}

#[test]
fn an_answer_that_is_no_release_of_usta_leaves_the_cask_as_it_is() {
    let tap = Tap::new();
    let before = fs::read(tap.path(CASK)).unwrap();
    let good = format!("sha256:{HASH}");
    let refused = |why: &str| {
        let told = tap.follows();
        let said = String::from_utf8_lossy(&told.stderr).into_owned();
        assert!(!told.status.success(), "{why}: {told:?}");
        assert!(said.contains(why), "{why}: {said}");
        assert_eq!(fs::read(tap.path(CASK)).unwrap(), before, "{why}");
    };

    for tag in [
        "v0.15.0",
        "usage",
        "v0.15.0-beta.043",
        "0.15.0-beta.43",
        "v0.15.0-beta.43\"; system \"id\"; \"",
        "v0.15.0-beta.43\tsha256:0000",
    ] {
        tap.github_answers(&with_an_image(tag, HASH));
        refused("not v<version>-beta.<number>");
    }

    let no_image = release("v0.15.0-beta.43", &[("Other.dmg", Some(good.as_str()))]);
    tap.github_answers(&no_image);
    refused("GitHub gave no hash for the Usta.dmg of v0.15.0-beta.43");
    tap.github_answers(&release("v0.15.0-beta.43", &[("Usta.dmg", None)]));
    refused("GitHub gave no hash");
    for hash in ["sha256:xyz", "sha256:825030A1", "\"; system \"id\"; \""] {
        tap.github_answers(&release("v0.15.0-beta.43", &[("Usta.dmg", Some(hash))]));
        refused("GitHub gave no hash");
    }

    tap.github_says(&format!(
        "v0.15.0-beta.43\tsha256:{HASH}\nEVIL \"x\"\tsha256:{OTHER}\n"
    ));
    refused("GitHub answered in more than one line");

    tap.github_refuses();
    refused("");
    let asked = fs::read_to_string(tap.path("bin/gh.asked")).unwrap();
    assert!(
        asked
            .lines()
            .all(|line| line.starts_with("api repos/XXX1694/usta/releases/latest --jq ")),
        "{asked}"
    );
}
