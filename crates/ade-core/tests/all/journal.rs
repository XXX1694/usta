use std::env;
use std::fs;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{self, Command};
use std::thread;
use std::time::Duration;

use ade_core::journal::{self, FILE, Pen};
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::own_process::ran_in_its_own_process;

const FOLDER: &str = "USTA_TEST_JOURNAL";
const LINES: u32 = 3_000;
const PROMISED: u32 = 64;

fn begin(folder: &Path) {
    tracing_subscriber::registry().with(Pen::layer()).init();
    journal::begin(folder, "Usta 0.0.0 starts").unwrap();
}

#[derive(Debug)]
#[allow(dead_code)]
struct Config {
    token: &'static str,
    cookie: &'static str,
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
    let config = Config {
        token: "mark1",
        cookie: "sid=mark2",
    };
    tracing::warn!(?config, error = ?config, "a struct");
    tracing::warn!(token = "mark3", password = %"mark4", branch = "mark-5", pin = 4711, "fields");
    tracing::warn!(error = ?std::io::Error::other("mark6"), "an error of its own");
    tracing::warn!(error = %"a branch named mark-7 is there", "a branch was not created");
    tracing::warn!(title = "Fire Mark on Monday", "a title");
    let id = ade_core::SessionId::new();
    tracing::warn!(session = %id, tries = 3, held = true, kind = "BranchExists", "what may stay");
    tracing::warn!("the last line is here");
    journal::end("Usta quits");

    let told = written(folder.path());
    assert!(told.contains("the last line is here"), "{told}");
    assert!(told.lines().last().unwrap().ends_with("Usta quits"));
    let stays = format!("what may stay session={id} tries=3 held=true kind=BranchExists");
    assert!(told.contains(&stays), "{told}");
    assert!(told.contains("a folder is not there root=…"), "{told}");
    assert!(told.contains("cannot read MARK_KEY=<key>"), "{told}");
    assert!(!told.contains("4711"), "{told}");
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
    let nameless = |name: &str, dies: fn()| {
        let thread = thread::Builder::new().name(name.to_owned()).spawn(dies);
        assert!(thread.unwrap().join().is_err());
    };
    nameless("agent of /Users/anna/слово", || {
        let who = "слово".to_owned();
        panic!("no session for {who}");
    });
    nameless("usta-code", || std::panic::panic_any(42));
    nameless("usta-lines", || panic!("attempt to add\nслово"));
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
    let own_words = "in words of its own, which stay out of the log";
    for (thread, words) in [
        ("a thread", own_words),
        ("usta-code", own_words),
        ("usta-lines", "attempt to add"),
    ] {
        let panic = format!("PANIC in {thread} at crates/ade-core/tests/all/journal.rs:");
        let line = told.lines().find(|line| line.contains(&panic)).unwrap();
        assert!(line.ends_with(words), "{line}");
    }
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
            thread::sleep(Duration::from_secs(20));
        }
    }
}

fn is_held(folder: &Path) -> fs::File {
    is_all_written();
    let log = fs::File::open(folder.join(FILE)).unwrap();
    log.lock().unwrap();
    log
}

fn dies_here(folder: &Path) -> (Option<i32>, String) {
    let died = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env(FOLDER, folder)
        .output()
        .unwrap();
    (died.status.signal(), written(folder))
}

fn the_last_are_there(told: &str, lines: u32) {
    let mut told = told.lines();
    for number in lines - PROMISED..lines {
        let words = format!("on the way number={number}");
        assert!(
            told.any(|line| line.ends_with(&words)),
            "{number} of {lines} is not in its place"
        );
    }
    let last = told.last().unwrap();
    assert!(last.starts_with("Usta was ended by signal "), "{last}");
}

#[test]
fn lines_that_found_no_place_in_the_queue_are_there_after_a_crash() {
    const FLOOD: u32 = 10_000;
    if let Some(folder) = env::var_os(FOLDER) {
        begin(Path::new(&folder));
        let _held = is_held(Path::new(&folder));
        for number in 0..FLOOD {
            tracing::warn!(number, "on the way");
        }
        die("abort");
    }
    let folder = tempfile::tempdir().unwrap();
    let (signal, told) = dies_here(folder.path());
    assert_eq!(signal, Some(libc::SIGABRT));
    the_last_are_there(&told, FLOOD);
}

#[test]
fn of_several_threads_that_crash_the_first_finishes_its_words() {
    if let Some(folder) = env::var_os(FOLDER) {
        begin(Path::new(&folder));
        let _held = is_held(Path::new(&folder));
        for number in 0..LINES {
            tracing::warn!(number, "on the way");
        }
        for _ in 0..6 {
            thread::spawn(|| die("a bad address"));
        }
        thread::sleep(Duration::from_secs(20));
    }
    for _ in 0..5 {
        let folder = tempfile::tempdir().unwrap();
        let (signal, told) = dies_here(folder.path());
        assert_eq!(signal, Some(libc::SIGSEGV));
        the_last_are_there(&told, LINES);
    }
}

#[test]
fn what_was_cut_at_a_panic_comes_whole_when_usta_goes_on() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    begin(folder.path());
    let held = is_held(folder.path());
    for number in 0..PROMISED - 4 {
        tracing::warn!(number, "on the way");
    }
    journal::tell(&format!(
        "a long story{} and its end",
        " goes on".repeat(300)
    ));
    assert!(thread::spawn(|| panic!("attempt to add")).join().is_err());
    let at_once = written(folder.path());
    assert!(at_once.contains("a long story"), "{at_once}");
    assert!(!at_once.contains("and its end"));
    let mut panic = at_once
        .lines()
        .skip_while(|it| !it.contains("PANIC in a thread"));
    assert!(panic.next().unwrap().ends_with("attempt to add"));
    let place = panic.next().unwrap();
    assert!(place.starts_with("    from the start of the program: 0x"));

    drop(held);
    is_all_written();
    let told = written(folder.path());
    assert!(told.contains("goes on and its end"), "{told}");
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
        let ended = format!("Usta was ended by signal {signal}");
        assert_eq!(told.lines().last(), Some(ended.as_str()), "{way}");
        let mut lines = told.lines();
        for number in LINES - PROMISED..LINES {
            let words = format!("on the way number={number}");
            assert!(
                lines.any(|line| line.ends_with(&words)),
                "{way}: {number} of {LINES} is not in its place"
            );
        }
    }
}

fn may_write(bytes: u64) {
    let limit = libc::rlimit {
        rlim_cur: bytes,
        rlim_max: libc::RLIM_INFINITY,
    };
    unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &raw const limit), 0);
    }
}

fn is_all_written() {
    while !journal::is_written() {
        thread::sleep(Duration::from_millis(5));
    }
}

fn fills_what_it_may(folder: &Path) {
    is_all_written();
    let size = || fs::metadata(folder.join(FILE)).unwrap().len();
    may_write(size() + 2_000);
    for number in 0..=200 {
        tracing::warn!(number, "a line for which there may be no room");
    }
    is_all_written();
}

#[test]
fn a_crash_after_a_failed_write_harms_no_other_file() {
    const VICTIM: &str = "a file that was opened when the disk was full";
    if let Some(folder) = env::var_os(FOLDER) {
        let folder = Path::new(&folder);
        begin(folder);
        fills_what_it_may(folder);
        let others: Vec<_> = (0..16)
            .map(|number| {
                let file = folder.join(format!("other-{number}"));
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(file)
                    .unwrap()
            })
            .collect();
        die("a signal of somebody");
        drop(others);
        unreachable!("it was to die");
    }
    let folder = tempfile::tempdir().unwrap();
    let others = || (0..16).map(|number| folder.path().join(format!("other-{number}")));
    others().for_each(|other| fs::write(other, VICTIM).unwrap());
    let died = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env(FOLDER, folder.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&died.stdout);
    assert_eq!(died.status.signal(), Some(libc::SIGBUS), "{said}");
    for other in others() {
        assert_eq!(fs::read_to_string(other).unwrap(), VICTIM);
    }
}

#[test]
fn lines_a_full_disk_did_not_take_are_counted() {
    if ran_in_its_own_process() {
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    begin(folder.path());
    fills_what_it_may(folder.path());
    may_write(u64::MAX >> 1);
    tracing::warn!("there is room again");
    journal::end("Usta quits");

    let told = written(folder.path());
    let (_, after) = told.split_once("could not be written").unwrap();
    assert!(told.contains(" lines before this one could not be written"));
    assert!(after.contains("there is room again"), "{told}");
    let is_whole = |line: &str| line.starts_with("2026-") || line.starts_with("20");
    assert!(told.lines().all(is_whole), "{told}");
}
