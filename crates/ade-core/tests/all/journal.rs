use std::env;
use std::fs;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{self, Command};
use std::thread;

use ade_core::journal::{self, FILE, Pen};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::common::own_process::ran_in_its_own_process;

const FOLDER: &str = "USTA_TEST_JOURNAL";
const LINES: u32 = 3_000;

fn begin(folder: &Path) {
    tracing_subscriber::registry().with(Pen::layer()).init();
    journal::begin(folder, "Usta 0.0.0 starts").unwrap();
}

fn written(folder: &Path) -> String {
    fs::read_to_string(folder.join(FILE)).unwrap()
}

#[test]
fn the_log_never_holds_the_mark() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    begin(folder.path());
    let home = env::home_dir().unwrap();
    let person = home.file_name().unwrap().to_string_lossy().into_owned();
    let place = home.join("Work/Secret Mark Shop");
    let env_file =
        "MARK_DB=postgres://mark:mark-pass@db.mark.io/shop\nMARK_KEY=mark42\nPIN=markpin";
    let said = "please rename the mark of the shop\nand the second mark";
    let error = std::io::Error::other(format!("open {}: no such entry", place.display()));

    tracing::warn!(root = %place.display(), "a folder is not there");
    tracing::warn!(root = ?place, %error, "a folder is not there");
    tracing::warn!(key = "ghp_mark0123456789", "a token");
    tracing::warn!("Authorization: Bearer mark-short");
    tracing::warn!(who = "mark@example.com", "a letter");
    tracing::warn!(said = env_file, "the file .env");
    tracing::warn!(said = ?env_file, "the file .env");
    tracing::warn!("cannot read MARK_KEY=mark42 password: markpin");
    tracing::warn!(text = ?said, "a message");
    tracing::warn!(answer = r#"400 {"error":"mark"}"#, "an answer");
    tracing::warn!("signed in as {person} in {}", home.display());
    tracing::warn!("the last line is here");
    journal::end("Usta quits");

    let told = written(folder.path());
    assert!(told.contains("the last line is here"), "{told}");
    assert!(told.lines().last().unwrap().ends_with("Usta quits"));
    assert!(told.contains("a folder is not there root=<path>"), "{told}");
    assert!(told.contains("MARK_KEY=<key> password: <key>"), "{told}");
    for line in told.lines() {
        let line = line
            .replace("MARK_KEY=<key>", "")
            .replace("MARK_DB=<key>", "");
        assert!(!line.to_lowercase().contains("mark"), "{line}");
        assert!(
            !line.contains(&person) && !line.contains("Secret"),
            "{line}"
        );
    }
}

#[test]
fn a_panic_is_in_the_log_with_its_stack_and_without_the_text() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    begin(folder.path());
    let words = "моё слово".to_owned();
    let broken = thread::Builder::new()
        .name("usta-test".to_owned())
        .spawn(move || words[..3].len());
    assert!(broken.unwrap().join().is_err());
    tracing::warn!("the others go on");
    journal::end("Usta quits");

    let told = written(folder.path());
    let panic = told.split_once("PANIC in usta-test at ").unwrap().1;
    assert!(
        panic.starts_with("crates/ade-core/tests/all/journal.rs:"),
        "{told}"
    );
    assert!(panic.contains("is not a char boundary"), "{told}");
    assert!(
        panic.contains("\n    from the start of the program: 0x"),
        "{told}"
    );
    assert!(
        !told.contains("слово") && !told.contains("/Users/"),
        "{told}"
    );
    assert!(told.contains("the others go on"), "{told}");
}

fn die(way: &str) {
    match way {
        "abort" => process::abort(),
        "a bad address" => {
            let nowhere = std::hint::black_box(16 as *const u8);
            unsafe { nowhere.read_volatile() };
        }
        _ => {
            let own = i32::try_from(process::id()).unwrap();
            unsafe { libc::kill(own, libc::SIGBUS) };
            thread::sleep(std::time::Duration::from_secs(20));
        }
    }
}

#[test]
fn the_last_line_before_a_crash_is_written() {
    const WAY: &str = "USTA_TEST_WAY_TO_DIE";
    if let Some(folder) = env::var_os(FOLDER) {
        begin(Path::new(&folder));
        for number in 0..LINES {
            tracing::warn!(number, "on the way");
        }
        die(&env::var(WAY).unwrap());
        unreachable!("it was to die");
    }
    for (way, signal) in [
        ("abort", libc::SIGABRT),
        ("a bad address", libc::SIGSEGV),
        ("a signal of somebody", libc::SIGBUS),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let died = Command::new(env::current_exe().unwrap())
            .args(["--exact", thread::current().name().unwrap()])
            .env(FOLDER, folder.path())
            .env(WAY, way)
            .output()
            .unwrap();
        assert_eq!(died.status.signal(), Some(signal), "{way}");
        let told = written(folder.path());
        let last: Vec<&str> = told.lines().rev().take(2).collect();
        assert_eq!(
            last[0],
            format!("Usta was ended by signal {signal}"),
            "{way}"
        );
        assert!(
            last[1].ends_with(&format!("on the way number={}", LINES - 1)),
            "{way}: {}",
            last[1]
        );
    }
}
