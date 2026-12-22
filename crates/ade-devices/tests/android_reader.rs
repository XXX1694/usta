#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::{Device, Program};
use tempfile::TempDir;

const PAGE: &str = r#"<hierarchy rotation="0"><node class="android.widget.TextView" text="Fast &#10;page" bounds="[0,0][90,40]"></node></hierarchy>"#;
const DUMP: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node class="android.widget.TextView" text="Slow page" bounds="[0,0][90,40]" /></hierarchy>UI hierchary dumped to: /dev/tty"#;

struct Emulator {
    folder: TempDir,
    adb: PathBuf,
}

impl Emulator {
    fn whose_reader(answers: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let adb = folder.path().join("adb");
        let script = format!(
            r#"#!/bin/sh
here="{here}"
case "$*" in
  *uiautomator*) echo dump >> "$here/calls"; cat "$here/dump"; exit 0 ;;
  *app_process*) echo reader >> "$here/calls" ;;
  *) exit 1 ;;
esac
size=$(printf '%s' "$*" | sed 's/.*head -c \([0-9]*\).*/\1/')
head -c "$size" > "$here/dex"
turn=$(grep -c reader "$here/calls")
{answers}
"#,
            here = folder.path().display()
        );
        fs::write(folder.path().join("dump"), DUMP).unwrap();
        fs::write(folder.path().join("page"), format!("page 12 {PAGE}\n")).unwrap();
        fs::write(&adb, script).unwrap();
        Self { folder, adb }
    }

    fn device(&self) -> AndroidDevice {
        Sdk::with(
            Program::at("/bin/sh").with(&[&self.adb.to_string_lossy()]),
            None,
        )
        .reading_fast()
        .attach("emulator-5554")
        .unwrap()
    }

    fn calls(&self) -> Vec<String> {
        let calls = fs::read_to_string(self.folder.path().join("calls"));
        calls
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

const ANSWERS_EVERY_TIME: &str =
    r#"echo ready; while read -r line; do cat "$here/page"; done; echo gone >> "$here/calls""#;

fn read(device: &mut AndroidDevice) -> String {
    device.tree().unwrap().outline()
}

fn shipped(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("android-reader")
        .join(name)
}

#[test]
fn one_reader_answers_every_reading_and_leaves_with_the_device() {
    let emulator = Emulator::whose_reader(ANSWERS_EVERY_TIME);
    let mut device = emulator.device();
    for _ in 0..5 {
        assert!(read(&mut device).contains("Fast"));
    }
    assert_eq!(emulator.calls(), ["reader"]);
    let sent = fs::read(emulator.folder.path().join("dex")).unwrap();
    assert_eq!(sent, fs::read(shipped("reader.dex")).unwrap());

    drop(device);
    let line = format!("{} -s emulator-5554 shell", emulator.adb.display());
    let left = Command::new("pgrep").args(["-f", &line]).output().unwrap();
    assert!(!left.status.success(), "the reader outlived its device");
}

#[test]
fn an_android_the_reader_does_not_fit_is_read_the_old_way_from_then_on() {
    let emulator = Emulator::whose_reader("echo unfit Android 13 keeps old elements; cat");
    let mut device = emulator.device();
    for _ in 0..3 {
        assert!(read(&mut device).contains("Slow page"));
    }
    assert_eq!(emulator.calls(), ["reader", "dump", "dump", "dump"]);
}

#[test]
fn a_reader_that_dies_is_started_again_and_the_reading_is_not_lost() {
    let dies_once = r#"echo ready; read -r line; cat "$here/page"
if [ "$turn" = 1 ]; then read -r line; exit 1; fi
while read -r line; do cat "$here/page"; done"#;
    let emulator = Emulator::whose_reader(dies_once);
    let mut device = emulator.device();
    let read: Vec<bool> = (0..4).map(|_| read(&mut device).contains("Fast")).collect();
    assert_eq!(read, [true, false, true, true]);
    assert_eq!(emulator.calls(), ["reader", "dump", "reader"]);
}

#[test]
fn a_reader_that_never_works_is_tried_three_times_and_no_more() {
    for broken in [
        "exit 1",
        "echo 'app_process: not found'; exit 127",
        "echo lost no window is in front; cat",
    ] {
        let emulator = Emulator::whose_reader(broken);
        let mut device = emulator.device();
        for _ in 0..5 {
            assert!(read(&mut device).contains("Slow page"), "{broken}");
        }
        let calls = emulator.calls();
        assert_eq!(calls.iter().filter(|call| *call == "reader").count(), 3);
        assert_eq!(calls.iter().filter(|call| *call == "dump").count(), 5);
    }
}

#[test]
fn a_screen_that_another_program_reads_is_waited_for() {
    let taken_for_a_while = r#"echo ready
asked=0; page=$(cat "$here/page")
while read -r line; do
  asked=$((asked + 1)); echo asked >> "$here/calls"
  if [ $asked -lt 4 ]; then echo "lost UiAutomationService Proxy@96b9a89already registered!"
  else printf '%s\n' "$page"; fi
done"#;
    let emulator = Emulator::whose_reader(taken_for_a_while);
    assert!(read(&mut emulator.device()).contains("Fast"));
    assert_eq!(
        emulator.calls(),
        ["reader", "asked", "asked", "asked", "asked"]
    );
}

#[test]
fn a_window_that_only_just_opened_is_looked_at_again() {
    let opens = r#"echo ready; asked=0; page=$(cat "$here/page")
while read -r line; do
  asked=$((asked + 1)); echo asked >> "$here/calls"
  if [ $asked -lt 4 ]; then echo 'page 3 <hierarchy rotation="0"><node class="android.widget.FrameLayout" bounds="[0,0][9,9]"></node></hierarchy>'
  else printf '%s\n' "$page"; fi
done"#;
    let emulator = Emulator::whose_reader(opens);
    assert!(read(&mut emulator.device()).contains("Fast"));
    assert_eq!(emulator.calls().len(), 5);
}

#[test]
fn a_screen_that_never_says_a_word_is_waited_for_once() {
    let silent = r#"echo ready; while read -r line; do echo asked >> "$here/calls"
echo 'page 3 <hierarchy rotation="0"><node class="android.view.SurfaceView" bounds="[0,0][9,9]"></node></hierarchy>'; done"#;
    let emulator = Emulator::whose_reader(silent);
    let mut device = emulator.device();
    read(&mut device);
    let asked = emulator.calls().len();
    assert!(asked > 3, "it was not looked at again");
    for _ in 0..3 {
        read(&mut device);
    }
    assert_eq!(emulator.calls().len(), asked + 3);
}

#[test]
fn a_screen_that_another_program_keeps_is_said_so() {
    let taken =
        r#"echo ready; while read -r line; do echo "lost Proxy@1already registered!"; done"#;
    let emulator = Emulator::whose_reader(taken);
    let mut device = emulator.device();
    let begun = Instant::now();
    let error = device.tree().unwrap_err().to_string();
    assert!(
        error.contains("Another program reads the screen"),
        "{error}"
    );
    assert!(begun.elapsed() < Duration::from_secs(8));
    assert_eq!(emulator.calls(), ["reader"], "a dump would only be killed");
}

#[test]
fn the_shipped_reader_is_built_from_the_source_beside_it() {
    let checked = Command::new("shasum")
        .args(["-a", "256", "-c", "SHA256SUMS"])
        .current_dir(shipped(""))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&checked.stdout).into_owned();
    assert!(
        checked.status.success(),
        "run android-reader/build.sh: {said}"
    );
    assert!(said.contains("reader.dex: OK"));
    let listed = fs::read_to_string(shipped("SHA256SUMS")).unwrap();
    for source in fs::read_dir(shipped("src/dev/usta/reader")).unwrap() {
        let name = source.unwrap().file_name();
        assert!(listed.contains(&*name.to_string_lossy()), "{name:?}");
    }
}

fn swipes(answer: &str) -> (Emulator, Result<(), String>) {
    let answers = format!(
        r#"echo ready; while read -r line; do echo "$line" >> "$here/calls"; {answer}; done"#
    );
    let emulator = Emulator::whose_reader(&answers);
    let swiped = emulator.device().swipe((540, 1800), (540, 600));
    (emulator, swiped.map_err(|error| error.to_string()))
}

const SWIPE: &str = "swipe 540 1800 540 600 300";

#[test]
fn a_swipe_is_drawn_by_a_finger_that_sends_every_move() {
    let (emulator, swiped) = swipes("echo swiped");
    assert_eq!(swiped, Ok(()));
    assert_eq!(emulator.calls(), ["reader", SWIPE]);
}

#[test]
fn an_emulator_too_slow_for_a_swipe_says_so_and_is_not_swiped_another_way() {
    let (emulator, swiped) = swipes("echo slow 4200");
    let why = swiped.unwrap_err();
    assert!(why.contains("needed 4.2 s to notice a finger"), "{why}");
    assert!(why.contains("Nothing was swiped"), "{why}");
    assert_eq!(emulator.calls(), ["reader", SWIPE]);
}

#[test]
fn a_swipe_that_got_lost_halfway_is_not_repeated_in_silence() {
    let (emulator, swiped) = swipes("exit 1");
    let why = swiped.unwrap_err();
    assert!(why.contains("may have arrived only in part"), "{why}");
    assert_eq!(emulator.calls(), ["reader", SWIPE]);
}

#[test]
fn a_screen_that_another_program_reads_is_swiped_all_the_same() {
    let taken = r#"echo "lost Proxy@1already registered!"
while read -r line; do echo "$line" >> "$here/calls"; echo swiped; done"#;
    let emulator = Emulator::whose_reader(taken);
    emulator.device().swipe((540, 1800), (540, 600)).unwrap();
    assert_eq!(emulator.calls(), ["reader", SWIPE]);
}

#[test]
fn an_android_that_lends_no_finger_is_swiped_the_old_way() {
    let stage = support::Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    device.swipe((540, 1800), (540, 600)).unwrap();
    let old = "-s emulator-5554 shell input swipe 540 1800 540 600 300";
    assert_eq!(adb.calls(), [old]);
}
