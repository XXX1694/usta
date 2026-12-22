#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::{Child, Command, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use ade_devices::Device;
use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::live::{Live, Pace, State};

const SERIAL: &str = "emulator-5554";
const PATIENCE: Duration = Duration::from_secs(240);
const SETTINGS: &str = "com.android.settings";
const HOMES: [&str; 2] = ["/.Settings ", "SettingsHomepageActivity"];

struct Emulator(Child);

impl Emulator {
    fn of_a_person() -> Self {
        assert!(!said("adb", &["devices"]).contains("emulator-"), "one runs");
        let avd = Sdk::locate().unwrap().avds().unwrap().remove(0);
        let words = "-read-only -no-window -no-audio -no-snapshot-load -no-snapshot-save -gpu host";
        let started = Command::new(tool("emulator/emulator"))
            .args(["-avd", &avd])
            .args(words.split(' '))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        Self(started.unwrap())
    }

    fn is_told(&self, signal: &str) {
        let process = said("pgrep", &["-P", &self.0.id().to_string()]);
        for process in [self.0.id().to_string(), process.trim().to_owned()] {
            let _ = Command::new("kill").args([signal, &process]).status();
        }
    }
}

impl Drop for Emulator {
    fn drop(&mut self) {
        self.is_told("-CONT");
        said("adb", &["-s", SERIAL, "emu", "kill"]);
        let _ = self.0.wait();
    }
}

fn tool(path: &str) -> String {
    format!(
        "{}/Library/Android/sdk/{path}",
        std::env::var("HOME").unwrap()
    )
}

fn said(program: &str, words: &[&str]) -> String {
    let program = match program {
        "adb" => tool("platform-tools/adb"),
        other => other.to_owned(),
    };
    let output = Command::new(program).args(words).output().unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn shell(words: &str) -> String {
    said("adb", &["-s", SERIAL, "shell", words])
}

fn until(what: &str, patience: Duration, done: impl Fn() -> bool) -> Duration {
    let begun = Instant::now();
    while !done() {
        assert!(begun.elapsed() < patience, "no {what}");
        sleep(Duration::from_millis(100));
    }
    begun.elapsed()
}

fn has_started() -> bool {
    shell("getprop sys.boot_completed").trim() == "1"
}

fn source(live: &Live) -> (String, Option<String>) {
    let status = live.status();
    let source = status.borrow().source.clone();
    (source.name, source.not_the_best)
}

fn in_front() -> String {
    let all = shell("dumpsys activity activities");
    let line = all
        .lines()
        .find(|line| line.contains("topResumedActivity") || line.contains("mResumedActivity"));
    line.unwrap_or_default().trim().to_owned()
}

fn is_at_home() -> bool {
    let in_front = in_front();
    HOMES.iter().any(|home| in_front.contains(home))
}

fn settings_afresh(device: &mut AndroidDevice) {
    shell(&format!("am force-stop {SETTINGS}"));
    let begun = Instant::now();
    while !is_at_home() {
        assert!(begun.elapsed() < Duration::from_secs(90), "{}", in_front());
        device.open(SETTINGS).unwrap();
        sleep(Duration::from_secs(2));
    }
    sleep(Duration::from_secs(1));
}

fn swiped(device: &mut AndroidDevice) {
    let texts = |device: &mut AndroidDevice| device.tree().unwrap().outline();
    for _ in 0..5 {
        settings_afresh(device);
        let before = texts(device);
        let begun = Instant::now();
        device.swipe((640, 1900), (640, 900)).unwrap();
        println!("--- a swipe took {} ms", begun.elapsed().as_millis());
        sleep(Duration::from_millis(700));
        assert!(is_at_home(), "a row was opened");
        assert_ne!(texts(device), before, "nothing moved");
    }
    settings_afresh(device);
    let before = texts(device);
    shell(&format!("am freeze --sticky {SETTINGS}"));
    let thawing = thread::spawn(|| {
        sleep(Duration::from_secs(4));
        shell(&format!("am unfreeze --sticky {SETTINGS}"));
    });
    let refused = device.swipe((640, 1900), (640, 900)).map(|()| "swiped");
    thawing.join().unwrap();
    println!("--- while Settings slept: {refused:?}");
    let why = refused.unwrap_err().to_string();
    assert!(why.contains("Nothing was swiped"), "{why}");
    sleep(Duration::from_secs(1));
    assert!(is_at_home(), "a row was opened");
    assert_eq!(texts(device), before, "it was swiped after all");
}

#[test]
#[ignore = "boots the real emulator: cargo test -p ade-devices --test android_slow_live -- --ignored --nocapture"]
fn an_emulator_that_was_frozen_gets_its_live_picture_and_a_swipe_is_never_a_tap() {
    let emulator = Emulator::of_a_person();
    until("adb", PATIENCE, || {
        shell("getprop ro.build.version.sdk")
            .trim()
            .parse::<u32>()
            .is_ok()
    });
    let mut device = Sdk::locate().unwrap().attach(SERIAL).unwrap();
    println!("--- had started when Usta came: {}", has_started());
    emulator.is_told("-STOP");
    let begun = Instant::now();
    let live = device.live().unwrap();
    println!(
        "--- after {:.1} s: {:?}",
        begun.elapsed().as_secs_f32(),
        source(&live)
    );
    assert_eq!(source(&live).0, "Screenshots");
    live.pace(Pace::Full);
    sleep(Duration::from_secs(5));
    emulator.is_told("-CONT");
    let came = until("live picture", PATIENCE, || {
        source(&live).0 == "Emulator stream"
    });
    println!(
        "--- the live picture came after {:.1} s",
        came.as_secs_f32()
    );
    assert_eq!(source(&live).1, None);
    until("picture", Duration::from_secs(20), || {
        live.status().borrow().state == State::Live && live.pictures().borrow().is_some()
    });
    assert!(
        live.shape().is_some() && !live.model().is_empty(),
        "{:?}",
        live.model()
    );

    until("a start", PATIENCE, has_started);
    sleep(Duration::from_secs(5));
    swiped(&mut device);
}
