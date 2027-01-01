use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

const BRANCH: &str = "super/work";
const KEPT: [(&str, &str); 12] = [
    (
        "crates/ade-core/Cargo.toml",
        "[package]\nname = \"ade-core\"\n",
    ),
    ("crates/ade-core/src/lib.rs", "one\n"),
    (
        "crates/ade-vim/Cargo.toml",
        "[package]\nname = \"ade-vim\"\n",
    ),
    ("crates/ade-vim/src/lib.rs", "one\n"),
    (
        "crates/ade-host/Cargo.toml",
        "[package]\nname = \"ade-host\"\n\n[dependencies]\nade-core.workspace = true\n",
    ),
    (
        "crates/ade-ui/Cargo.toml",
        "[package]\nname = \"ade-ui\"\n\n[dependencies]\nade-core.workspace = true\nade-vim = { workspace = true }\n",
    ),
    ("crates/ade-ui/src/lib.rs", "one\n"),
    ("scripts/play.sh", "one\n"),
    ("docs/CRATES.md", "one\n"),
    ("README.ru.md", "one\n"),
    (".github/workflows/dmg.yml", "one\n"),
    ("assets/icon.svg", "one\n"),
];

struct Work {
    room: TempDir,
}

impl Work {
    fn on_a_branch() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let work = Self {
            room: tempfile::tempdir().unwrap(),
        };
        for (path, text) in KEPT {
            work.put(path, text);
        }
        work.put("scripts/touched.sh", "");
        let ours = root.join("scripts/touched.sh");
        fs::copy(ours, work.room.path().join("scripts/touched.sh")).unwrap();
        work.git(&["init", "-q", "-b", "beta"]);
        work.saves("the quay");
        work.git(&["update-ref", "refs/remotes/origin/beta", "HEAD"]);
        work.git(&["switch", "-q", "-c", BRANCH]);
        work
    }

    fn put(&self, path: &str, text: &str) {
        let file = self.room.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn git(&self, asked: &[&str]) {
        let mut git = Command::new("git");
        let git = git.current_dir(self.room.path());
        let git = git.args(["-c", "user.name=Ada", "-c", "user.email=ada@example.com"]);
        let told = git.args(asked).output().unwrap();
        assert!(told.status.success(), "{told:?}");
    }

    fn saves(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }
}

fn touched_by(changed: &[&str]) -> BTreeMap<String, String> {
    let work = Work::on_a_branch();
    for path in changed {
        work.put(path, "two\n");
    }
    work.saves("a day of work");
    let told = Command::new("/bin/sh")
        .args(["scripts/touched.sh", BRANCH])
        .current_dir(work.room.path())
        .output()
        .unwrap();
    assert!(told.status.success(), "{told:?}");
    let said = String::from_utf8(told.stdout).unwrap();
    let pairs = said.lines().filter_map(|line| line.split_once('='));
    pairs
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

#[test]
fn what_the_tests_of_the_core_read_counts_as_the_core_on_a_working_branch() {
    let read_by_its_tests = [
        "scripts/play.sh",
        "scripts/shots/map/home.txt",
        ".claude/skills/verify-usta/references/features/home.md",
        ".claude/skills/verify-usta/references/sources.md",
        ".github/workflows/map.yml",
        "docs/CRATES.md",
        "README.ru.md",
        "CLAUDE.md",
        "crates/ade-ui/src/lib.rs",
    ];
    for path in read_by_its_tests {
        let touched = touched_by(&[path]);
        assert_eq!(touched["linux"], "ade-core", "{path}");
        assert_eq!(touched["crates"], "", "{path} asks for a Mac");
        assert_eq!(touched["parts"], "[]", "{path}");
        assert_eq!(touched["window"], "linux", "{path}");
    }
}

#[test]
fn a_crate_is_touched_with_those_that_depend_on_it_and_the_rest_touches_nothing() {
    let vim = touched_by(&["crates/ade-vim/src/lib.rs", "scripts/play.sh"]);
    assert_eq!(vim["linux"], "ade-core ade-vim");
    assert_eq!(vim["crates"], "");

    let core = touched_by(&["crates/ade-core/src/lib.rs", "docs/CRATES.md"]);
    assert_eq!(core["linux"], "ade-core");
    assert_eq!(core["crates"], "ade-host");
    assert_eq!(core["parts"], r#"[{"part":"crates","run":"crates"}]"#);

    for path in ["assets/icon.svg", ".github/workflows/dmg.yml", "AGENTS.md"] {
        let nothing = touched_by(&[path]);
        assert_eq!(nothing["linux"], "", "{path}");
        assert_eq!(nothing["parts"], "[]", "{path}");
    }
}
