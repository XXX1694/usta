use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::script::script;

const MAP: &str = ".claude/skills/verify-usta/references";
const OURS: [&str; 7] = [
    "scripts/play.sh",
    "scripts/map-walk.sh",
    "scripts/map-since.sh",
    "scripts/played/remote.py",
    "scripts/played/stage.py",
    "scripts/played/walk.py",
    "scripts/played/the_map.py",
];
const LIST: &str =
    "- [lanterns](lanterns.md): Light on the quay.\n- [harbour](harbour.md): Ships.\n";
const SOURCES: &str = "## lanterns\n\nCode: `ade-ui/src/lanterns`\n\n\
| Sub-feature | Since | Test |\n| - | - | - |\n\
| `lantern-lit` | 0.1.0 | `ade-ui/tests/all/lanterns.rs::a_lantern_is_lit` |\n\
| `lantern-out` | 0.1.0 | `ade-ui/src/lanterns/wick.rs::it_goes_out` |\n\
| `lantern-far` | 0.1.0 | none |\n\n\
## harbour\n\nCode: `ade-host/src/quay.rs`\n\n\
| Sub-feature | Since | Test |\n| - | - | - |\n\
| `ships-counted` | 0.1.0 | `ade-host/tests/all/quay.rs::ships_are_counted` |\n";
const KEPT: [(&str, &str); 11] = [
    (".gitignore", "target/\nout/\nbin/\n"),
    ("scripts/shots/map/lanterns.txt", "# scene home\n"),
    ("crates/ade-ui/src/lanterns/wick.rs", "one\n"),
    ("crates/ade-ui/src/sea.rs", "one\n"),
    (
        "crates/ade-ui/src/look/ready/black.toml",
        "id = \"black\"\n",
    ),
    ("crates/ade-ui/tests/all/lanterns.rs", "one\n"),
    ("crates/ade-host/src/quay.rs", "one\n"),
    ("crates/ade-host/tests/all/quay.rs", "one\n"),
    (
        "crates/ade-words/src/tongue.rs",
        "Tongue::English => \"en\",\n",
    ),
    (
        ".claude/skills/verify-usta/references/features/lanterns.md",
        "# Lanterns\n\nOne picture: `scripts/play.sh feature lanterns`.\n",
    ),
    (
        ".claude/skills/verify-usta/references/features/harbour.md",
        "# Harbour\n\nNo picture: the sea cannot be driven.\n",
    ),
];
const USTA_DRAWS: &str = r#"case "$1 ${2:-}" in "--scene ") echo 'usta: `--scene` needs one of: home' >&2; exit 1 ;; esac
printf '\211PNG\r\n\032\n' > "$(sed -n 's/^screenshot //p' "$USTA_SCRIPT")"
echo '{"ok":true}'"#;
const USTA_STUMBLES: &str = r#"case "$1 ${2:-}" in "--scene ") echo 'usta: `--scene` needs one of: home' >&2; exit 1 ;; esac
echo '{"ok":false,"error":"no element matches id:wick","line":"click id:wick"}'
exit 1"#;
const CARGO: &str = r#"echo "$*" >> "$0.asked"
case "$*" in
"test -p ade-core --test all feature_map::")
  echo "test feature_map::the_list_names_every_file ... ok"
  cat "$0.map" 2> /dev/null ;;
"test -p ade-ui --features driver --test all --no-fail-fast -- a_lantern_is_lit")
  echo "test lanterns::a_lantern_is_lit ... ok" ;;
"test -p ade-ui --features driver --lib --no-fail-fast -- it_goes_out")
  echo "test lanterns::wick::tests::it_goes_out ... $(cat "$0.wick")"
  [ "$(cat "$0.wick")" = ok ] || exit 101 ;;
"test -p ade-host --test all --no-fail-fast -- ships_are_counted")
  echo "test quay::$(cat "$0.ships" 2> /dev/null || echo ships_are_counted) ... ok" ;;
"build -p ade-ui -p ade-host --features ade-ui/driver") ;;
*) echo "error: nobody asked for cargo $*" >&2; exit 101 ;;
esac"#;
const MAP_FELL: &str = "test feature_map::every_id_of_a_recipe_exists ... FAILED\n\n\
---- feature_map::every_id_of_a_recipe_exists stdout ----\n\n\
thread 'feature_map::every_id_of_a_recipe_exists' panicked at crates/ade-core/tests/all/feature_map.rs:1:1:\n\
lanterns points at wick-trim\nnote: run with `RUST_BACKTRACE=1`\n\nfailures:\n";

pub(crate) struct Yard {
    room: TempDir,
    pub(crate) first: String,
}

impl Yard {
    pub(crate) fn with_a_change() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut yard = Self {
            room: tempfile::tempdir().unwrap(),
            first: String::new(),
        };
        for path in OURS {
            yard.put(path, "");
            fs::copy(root.join(path), yard.path(path)).unwrap();
        }
        for (path, text) in KEPT {
            yard.put(path, text);
        }
        yard.put(&format!("{MAP}/features/README.md"), LIST);
        yard.put(&format!("{MAP}/sources.md"), SOURCES);
        yard.git(&["init", "-q", "-b", "beta"]);
        yard.git(&["add", "-A"]);
        yard.git(&["commit", "-q", "-m", "the quay"]);
        yard.first = yard.git(&["rev-parse", "HEAD"]);
        for path in ["ade-ui/src/lanterns/wick.rs", "ade-ui/src/sea.rs"] {
            yard.put(&format!("crates/{path}"), "two\n");
        }
        yard.put("crates/ade-host/tests/all/quay.rs", "two\n");
        yard.has_a_usta_that(USTA_DRAWS);
        script(&yard.path("bin/cargo"), CARGO);
        yard.put("bin/cargo.wick", "ok");
        yard
    }

    pub(crate) fn settled() -> Self {
        let mut yard = Self::with_a_change();
        yard.git(&["add", "-A"]);
        yard.git(&["commit", "-q", "-m", "a day of work"]);
        yard.first = yard.git(&["rev-parse", "HEAD"]);
        yard
    }

    pub(crate) fn put(&self, path: &str, text: &str) {
        let file = self.path(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn has_a_usta_that(&self, does: &str) {
        script(&self.path("target/debug/ade-ui"), does);
        script(&self.path("target/play/ade-ui"), does);
    }

    pub(crate) fn path(&self, inside: &str) -> PathBuf {
        self.room.path().join(inside)
    }

    pub(crate) fn git(&self, asked: &[&str]) -> String {
        let mut git = Command::new("git");
        let git = git.current_dir(self.room.path());
        let git = git.args(["-c", "user.name=Ada", "-c", "user.email=ada@example.com"]);
        let told = git.args(asked).output().unwrap();
        assert!(told.status.success(), "{told:?}");
        String::from_utf8(told.stdout).unwrap().trim().to_owned()
    }

    pub(crate) fn command(&self, program: impl AsRef<OsStr>) -> Command {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(program);
        command
            .current_dir(self.room.path())
            .env("PATH", format!("{}:{path}", self.path("bin").display()));
        command
    }

    pub(crate) fn runs(&self, program: &str, asked: &[&str]) -> Output {
        let program = self.path(program);
        self.command(program).args(asked).output().unwrap()
    }

    fn walks(&self, more: &[&str]) -> (Option<i32>, String) {
        let asked = [&[self.first.as_str(), "--out", "out"], more].concat();
        let told = self.runs("scripts/map-walk.sh", &asked);
        let table = String::from_utf8_lossy(&told.stdout).into_owned();
        let refused = String::from_utf8_lossy(&told.stderr).into_owned();
        let table = if table.is_empty() { refused } else { table };
        (told.status.code(), table)
    }

    fn asked_of_cargo(&self) -> String {
        fs::read_to_string(self.path("bin/cargo.asked")).unwrap_or_default()
    }
}

fn row<'a>(table: &'a str, feature: &str) -> Vec<&'a str> {
    let begins = format!("| {feature} |");
    let row = table.lines().find(|line| line.starts_with(&begins));
    let row = row.unwrap_or_else(|| panic!("no row of {feature} in\n{table}"));
    row.trim_matches('|').split('|').map(str::trim).collect()
}

#[test]
fn a_walk_names_what_a_change_touches_replays_it_and_runs_its_tests() {
    let yard = Yard::with_a_change();
    let (code, table) = yard.walks(&[]);
    assert_eq!(code, Some(0), "{table}");
    let lanterns = [
        "lanterns",
        "1: `ade-ui/src/lanterns/wick.rs`",
        "as it was",
        "`pictures/en/black/lanterns-1440x900.png`",
        "2 green, 1 without a test",
        "",
    ];
    assert_eq!(row(&table, "lanterns"), lanterns);
    let harbour = row(&table, "harbour");
    assert_eq!(harbour[1], "1: `ade-host/tests/all/quay.rs`");
    assert_eq!(harbour[3], "no picture: the sea cannot be driven.");
    assert_eq!(harbour[4], "1 green");
    assert!(table.contains("feature_map::`): 1 of 1 green"), "{table}");
    assert!(table.contains("no feature of the map names (1):\n- `crates/ade-ui/src/sea.rs`"));
    assert!(table.ends_with("Result: they agree.\n"), "{table}");
    assert!(
        yard.path("out/pictures/en/black/lanterns-1440x900.png")
            .exists()
    );
    assert_eq!(
        fs::read_to_string(yard.path("out/table.md")).unwrap(),
        table
    );
    assert_eq!(yard.asked_of_cargo().lines().count(), 5);
}

#[test]
fn a_walk_is_red_for_a_failing_test_a_recipe_that_fell_and_a_map_that_lost_its_footing() {
    let yard = Yard::with_a_change();
    yard.put("bin/cargo.wick", "FAILED");
    let (code, table) = yard.walks(&[]);
    assert_eq!(code, Some(1), "{table}");
    let lanterns = row(&table, "lanterns");
    assert_eq!(lanterns[4], "1 green, 1 red, 1 without a test");
    assert_eq!(
        lanterns[5],
        "the map says `it_goes_out` holds `lantern-out`, and it fails"
    );
    assert!(
        table.contains("Result: they disagree in one place."),
        "{table}"
    );

    yard.put("bin/cargo.wick", "ok");
    yard.has_a_usta_that(USTA_STUMBLES);
    let (code, table) = yard.walks(&[]);
    assert_eq!(code, Some(1), "{table}");
    let lanterns = row(&table, "lanterns");
    assert_eq!(
        lanterns[3],
        "failed, `pictures/en/black/lanterns-1440x900.log`"
    );
    let fell = "the map plays `scripts/shots/map/lanterns.txt`, and the order `click id:wick` failed: \
                no element matches id:wick.";
    assert_eq!(lanterns[5], fell);
    assert!(
        yard.path("out/pictures/en/black/lanterns-1440x900.log")
            .exists()
    );

    yard.has_a_usta_that(USTA_DRAWS);
    yard.put("bin/cargo.map", MAP_FELL);
    let (code, table) = yard.walks(&[]);
    assert_eq!(code, Some(1), "{table}");
    assert!(table.contains("feature_map::`): 1 of 2 green"), "{table}");
    let told = "- `feature_map::every_id_of_a_recipe_exists`: lanterns points at wick-trim\n";
    assert!(table.contains(told), "{table}");
}

#[test]
fn a_quick_walk_builds_nothing_and_a_walk_can_be_asked_for_one_feature() {
    let yard = Yard::with_a_change();
    yard.put(
        &format!("{MAP}/features/harbour.md"),
        "# Harbour\n\nNo picture: fog.\n",
    );
    let (code, table) = yard.walks(&["--quick"]);
    assert_eq!(code, Some(0), "{table}");
    assert_eq!(row(&table, "harbour")[2], "changed");
    assert_eq!(row(&table, "lanterns")[3], "");
    assert!(table.contains("nothing was built, played or tested (--quick)"));
    assert_eq!(yard.asked_of_cargo(), "");

    let (code, table) = yard.walks(&["--only", "harbour"]);
    assert_eq!(code, Some(0), "{table}");
    assert!(!table.contains("| lanterns |"), "{table}");
    assert_eq!(row(&table, "harbour")[3], "no picture: fog.");
    let (code, table) = yard.walks(&["--only", "lighthouse"]);
    assert_eq!(code, Some(2), "{table}");
    assert!(
        table.contains("no feature 'lighthouse'. Known: lanterns, harbour"),
        "{table}"
    );
}

#[test]
fn a_test_the_map_names_that_did_not_run_is_a_disagreement() {
    let yard = Yard::with_a_change();
    yard.put("bin/cargo.ships", "ships_are_weighed");
    let (code, table) = yard.walks(&[]);
    assert_eq!(code, Some(1), "{table}");
    let harbour = row(&table, "harbour");
    assert_eq!(harbour[4], "1 not run");
    let says = "the map says `ships_are_counted` holds `ships-counted`, and no such test ran in \
                `ade-host`";
    assert_eq!(harbour[5], says);
    assert_eq!(row(&table, "lanterns")[5], "");
}

#[test]
fn a_change_of_the_player_touches_every_feature_that_has_a_picture() {
    let yard = Yard::settled();
    let (code, table) = yard.walks(&["--quick"]);
    assert_eq!(code, Some(0), "{table}");
    assert!(table.contains("| none | nothing of a feature changed |"));

    for part in ["scripts/play.sh", "scripts/played/stage.py"] {
        let grown = fs::read_to_string(yard.path(part)).unwrap() + "\n";
        yard.put(part, &grown);
    }
    let (code, table) = yard.walks(&["--quick"]);
    assert_eq!(code, Some(0), "{table}");
    let changed = "2: `scripts/play.sh`, `scripts/played/stage.py`";
    assert_eq!(row(&table, "lanterns")[1], changed);
    assert!(!table.contains("| harbour |"), "{table}");
}

#[test]
fn a_row_of_the_sources_that_changed_touches_its_feature_and_no_other() {
    let yard = Yard::settled();
    let renamed = SOURCES.replace("ships_are_counted", "ships_are_weighed");
    yard.put(&format!("{MAP}/sources.md"), &renamed);
    let (code, table) = yard.walks(&["--quick"]);
    assert_eq!(code, Some(0), "{table}");
    let changed = format!("1: `{MAP}/sources.md`");
    assert_eq!(row(&table, "harbour")[1], changed);
    assert_eq!(row(&table, "harbour")[2], "as it was");
    assert!(!table.contains("| lanterns |"), "{table}");
}
