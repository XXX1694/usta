use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::support::emulator::until;
use crate::watching::{Eye, chord, finger, load, notch, spread, swaying, type_like_a_person};
use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::live::{Act, Button, Live, Pace, Phase, Side, State, Turn};
use ade_devices::{Device, Target};

const AVD: &str = "Pixel_9_Pro_API35";
const PATIENCE: Duration = Duration::from_secs(240);
const SETTINGS: &str = "com.android.settings/.homepage.SettingsHomepageActivity";
const ADB: &str = "Library/Android/sdk/platform-tools/adb";
const SETTLE: Duration = Duration::from_secs(2);
const RUN: Duration = Duration::from_secs(10);
const NOTCH: f32 = 0.12;
const HOLDER: &str = "USTA_HOLDS_AN_EMULATOR";
const LEFTOVERS: &str = "^/[^ ]*/sdk/emulator/[^ ]*(qemu-system|netsimd|crashpad_handler)";
const HEADLESS: &str = "^/[^ ]*/qemu-system-[a-z0-9]*-headless";

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

struct Booted {
    sdk: Sdk,
    serial: String,
    device: AndroidDevice,
    live: Live,
    _alone: MutexGuard<'static, ()>,
}

fn left_running() -> String {
    let found = Command::new("pgrep").args(["-fl", LEFTOVERS]).output();
    String::from_utf8_lossy(&found.unwrap().stdout).into_owned()
}

fn left_in_temp() -> usize {
    let entries = fs::read_dir(env::temp_dir()).unwrap();
    let ours = |name: &str| name.starts_with("usta-screen-");
    entries
        .filter(|entry| ours(&entry.as_ref().unwrap().file_name().to_string_lossy()))
        .count()
}

fn nothing_is_left(patience: Duration) -> Duration {
    let begun = Instant::now();
    while !left_running().is_empty() {
        assert!(
            begun.elapsed() < patience,
            "still there: {}",
            left_running()
        );
        sleep(Duration::from_millis(100));
    }
    assert_eq!(left_in_temp(), 0);
    begun.elapsed()
}

impl Booted {
    fn alone() -> Booted {
        let alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        nothing_is_left(Duration::from_secs(15));
        let sdk = Sdk::locate().unwrap();
        let begun = Instant::now();
        let serial = sdk.boot(AVD, PATIENCE).unwrap();
        println!("booted {serial} in {:.1} s", begun.elapsed().as_secs_f32());
        let device = sdk.attach(&serial).unwrap();
        let begun = Instant::now();
        let live = device.live().unwrap();
        println!("live() took {} ms", begun.elapsed().as_millis());
        let source = live.status().borrow().source.clone();
        assert_eq!(source.not_the_best, None, "{source:?}");
        Booted {
            sdk,
            serial,
            device,
            live,
            _alone: alone,
        }
    }

    fn look(&self) -> Eye {
        self.live.pace(Pace::Full);
        let mut eye = Eye::on(&self.live);
        eye.new_look(Duration::from_secs(10)).expect("a picture");
        eye
    }

    fn settings(&mut self) {
        let adb = format!("{}/{ADB}", env::var("HOME").unwrap());
        let fresh = Command::new(adb)
            .args(["-s", &self.serial, "shell", "am", "force-stop"])
            .arg("com.android.settings")
            .status();
        assert!(fresh.unwrap().success());
        self.device.open(SETTINGS).unwrap();
        sleep(SETTLE);
    }

    fn names(&mut self) -> String {
        self.device.tree().unwrap().outline()
    }

    fn reference(&mut self, line_with: &str) -> String {
        let begun = Instant::now();
        let line = loop {
            let outline = self.names();
            let found = outline.lines().find(|line| line.contains(line_with));
            if let Some(line) = found {
                break line.to_owned();
            }
            let left = begun.elapsed() < Duration::from_secs(8);
            assert!(left, "no {line_with:?} in\n{outline}");
            sleep(Duration::from_millis(100));
        };
        let from = line.rfind('[').unwrap() + 1;
        line[from..line.len() - 1].to_owned()
    }

    fn end(self) {
        self.live.close();
        let begun = Instant::now();
        self.sdk.shut_down(&self.serial).unwrap();
        let took = begun.elapsed().as_secs_f32();
        nothing_is_left(Duration::from_secs(5));
        println!("shut down in {took:.1} s, nothing left");
    }
}

impl Drop for Booted {
    fn drop(&mut self) {
        let _ = self.sdk.shut_down(&self.serial);
    }
}

fn moving(live: &Live, eye: &mut Eye, lasting: Duration) -> f64 {
    let hand = swaying(live, lasting);
    let begun = Instant::now();
    let (mut gaps, mut ages) = (Vec::new(), Vec::new());
    let mut last: Option<Instant> = None;
    while begun.elapsed() < lasting {
        let Some(seen) = eye.new_look(lasting.saturating_sub(begun.elapsed())) else {
            break;
        };
        ages.push(seen.at - seen.taken);
        if let Some(last) = last.replace(seen.at) {
            gaps.push(seen.at - last);
        }
    }
    let rate = ages.len() as f64 / begun.elapsed().as_secs_f64();
    println!(
        "moving: {rate:.1} new pictures/s, gap {}, age {}, load {:.0}",
        spread(&gaps),
        spread(&ages),
        load()
    );
    hand.join().unwrap();
    rate
}

fn touching(live: &Live, eye: &mut Eye) -> Duration {
    let mut y = 0.6;
    finger(live, Phase::Down, y);
    for _ in 0..8 {
        y -= 0.01;
        finger(live, Phase::Move, y);
        sleep(Duration::from_millis(17));
    }
    let mut waits = Vec::new();
    for round in 0..40_u64 {
        eye.rest();
        sleep(Duration::from_micros(round * 7919 % 16_667));
        y += if round % 2 == 0 { -0.04 } else { 0.04 };
        let sent = Instant::now();
        finger(live, Phase::Move, y);
        let seen = eye.new_look(Duration::from_secs(2)).expect("a change");
        waits.push(seen.at - sent);
    }
    finger(live, Phase::Up, y);
    println!("touch to pixels: {}, load {:.0}", spread(&waits), load());
    waits.sort();
    waits[waits.len() / 2]
}

#[test]
#[ignore = "boots the real emulator: cargo test -p ade-devices --test live a_lone -- --ignored --nocapture"]
fn a_lone_notch_of_the_wheel_scrolls_a_real_emulator() {
    let mut booted = Booted::alone();
    let live = booted.live.clone();
    drop(booted.look());
    for by in [-NOTCH, NOTCH / 2.0] {
        booted.settings();
        let mut row = || {
            let row = booted.reference("\"Battery\"");
            let place = booted.device.place_of(&Target::Element(row));
            place.unwrap().center().y
        };
        if by > 0.0 {
            notch(&live, -NOTCH);
        }
        let before = row();
        notch(&live, by);
        let moved = row() - before;
        println!("a lone notch of {by} moved the list by {moved:.3}");
        assert!((moved - by).abs() < 0.03, "{moved}");
    }
    booted.end();
}

#[test]
#[ignore = "boots the real emulator: cargo test -p ade-devices --test live android_stream:: -- --ignored --nocapture --test-threads=1"]
fn a_real_emulator_is_watched_touched_turned_and_typed_into() {
    let mut booted = Booted::alone();
    let live = booted.live.clone();
    let shape = live.shape().expect("a shape").clone();
    println!("{}: {shape:?}", live.model());
    let begun = Instant::now();
    let mut eye = booted.look();
    println!("first picture after {} ms", begun.elapsed().as_millis());
    booted.settings();
    for _ in 0..4 {
        moving(&live, &mut eye, Duration::from_secs(5));
    }
    let mut rates = Vec::new();
    let mut waits = Vec::new();
    for _ in 0..3 {
        booted.settings();
        rates.push(moving(&live, &mut eye, RUN));
        booted.settings();
        waits.push(touching(&live, &mut eye));
    }

    booted.settings();
    let row = booted.reference("\"Network & internet\"");
    let place = booted.device.place_of(&Target::Element(row)).unwrap();
    let at = place.center();
    let before = booted.names();
    for phase in [Phase::Down, Phase::Cancel] {
        let touch = ade_devices::live::Touch::one(phase, at);
        live.hand().send(Act::Touch(touch));
        sleep(Duration::from_millis(250));
    }
    sleep(SETTLE);
    let kept = booted.names() == before;
    println!("a cancelled press left the page as it was: {kept}");
    for phase in [Phase::Down, Phase::Up] {
        let touch = ade_devices::live::Touch::one(phase, at);
        live.hand().send(Act::Touch(touch));
        sleep(Duration::from_millis(60));
    }
    sleep(SETTLE);
    let opened = booted.names().contains("Internet");
    println!(
        "a press after it opened the page: {}",
        opened && booted.names() != before
    );
    live.hand().send(Act::Button(Button::Back));

    booted.settings();
    let begun = Instant::now();
    live.hand().send(Act::Turn(Side::Left));
    until("the turned picture", || {
        live.pictures().borrow().as_ref().unwrap().held == Turn::ThreeQuarters
    });
    println!("turned after {} ms", begun.elapsed().as_millis());
    let turned = live.pictures().borrow().as_ref().unwrap().size;
    assert!(turned.0 > turned.1, "{turned:?}");
    sleep(SETTLE);
    let search = booted.reference("earch");
    let place = booted.device.place_of(&Target::Element(search)).unwrap();
    for phase in [Phase::Down, Phase::Up] {
        let touch = ade_devices::live::Touch::one(phase, place.center());
        live.hand().send(Act::Touch(touch));
        sleep(Duration::from_millis(60));
    }
    sleep(SETTLE);
    let found = booted.names().contains("textbox");
    println!("a touch on the turned picture found the search field: {found}");
    live.hand().send(Act::Turn(Side::Right));
    until("the upright picture", || {
        live.pictures().borrow().as_ref().unwrap().held == Turn::Upright
    });
    sleep(SETTLE);

    type_like_a_person(&live, "owner");
    sleep(SETTLE);
    chord(&live, 'a');
    chord(&live, 'x');
    sleep(Duration::from_millis(500));
    type_like_a_person(&live, "Привет, Уста");
    sleep(SETTLE);
    chord(&live, 'v');
    sleep(SETTLE);
    let typed = booted.names();
    let field = typed.lines().find(|line| line.contains("textbox")).unwrap();
    println!("typed: {}", field.trim());
    let trouble = live.hand().trouble().borrow().clone();
    booted.end_after(|| {
        assert_eq!(trouble, None);
        assert!(rates.iter().all(|rate| *rate > 50.0), "{rates:?}");
        assert!(waits.iter().all(|wait| *wait < Duration::from_millis(150)));
        assert!(kept && opened && found);
        assert!(field.contains("Привет, Устаowner"), "{field}");
    });
}

impl Booted {
    fn end_after(self, checks: impl FnOnce()) {
        self.end();
        checks();
    }
}

#[test]
#[ignore = "boots the real emulator, see above"]
fn an_emulator_that_dies_in_the_middle_closes_the_screen() {
    let booted = Booted::alone();
    let live = booted.live.clone();
    let _eye = booted.look();
    let _hand = swaying(&live, Duration::from_secs(3));
    sleep(Duration::from_secs(1));
    let killed = Command::new("pkill")
        .args(["-KILL", "-f", HEADLESS])
        .status();
    assert!(killed.unwrap().success());
    let begun = Instant::now();
    until("the end", || {
        matches!(live.status().borrow().state, State::Closed(_))
    });
    let said = live.status().borrow().state.clone();
    println!("{said:?} after {} ms", begun.elapsed().as_millis());
    drop(live);
    nothing_is_left(Duration::from_secs(10));
}

#[test]
#[ignore = "only a helper of the test below"]
fn holder() {
    if env::var_os(HOLDER).is_none() {
        return;
    }
    let booted = Booted::alone();
    let _eye = booted.look();
    println!("HOLDING");
    sleep(Duration::from_secs(600));
}

#[test]
#[ignore = "boots the real emulator, see above"]
fn an_emulator_leaves_by_itself_when_usta_is_killed() {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let mut usta = Command::new(env::current_exe().unwrap())
        .args([
            "android_stream::holder",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env(HOLDER, "1")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let said = BufReader::new(usta.stdout.take().unwrap());
    let holding = said
        .lines()
        .map_while(Result::ok)
        .any(|line| line == "HOLDING");
    assert!(holding, "the helper never held an emulator");
    sleep(Duration::from_secs(5));
    assert!(left_running().contains("qemu"));
    usta.kill().unwrap();
    usta.wait().unwrap();
    println!("Usta is killed, load {:.0}", load());
    let took = nothing_is_left(Duration::from_secs(120));
    println!(
        "the emulator left by itself after {:.0} s",
        took.as_secs_f32()
    );
}

#[test]
#[ignore = "boots the real emulator, see above"]
fn an_emulator_that_nobody_watches_stays_while_usta_lives() {
    let booted = Booted::alone();
    sleep(Duration::from_secs(100));
    assert!(left_running().contains("qemu"), "it left on its own");
    let _eye = booted.look();
    println!("still there after 100 s without a viewer, and it shows its screen");
    booted.end();
}
